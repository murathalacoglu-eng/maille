//! Incremental projections. The SQLite change queue is acknowledged only after
//! Tantivy commits. Recovery can replay the same keys without duplicate hits.
use super::*;
use tantivy::{
    Index, Order, TantivyDocument, Term as T,
    collector::TopDocs,
    doc,
    query::{BooleanQuery, Occur, TermQuery},
    schema::IndexRecordOption,
    schema::{FAST, STORED, STRING, Schema, TEXT, Value},
};
fn schema() -> Schema {
    let mut s = Schema::builder();
    s.add_text_field("key", STRING);
    s.add_text_field("thread", STRING | STORED);
    s.add_i64_field("stamp", FAST);
    s.add_text_field("words", TEXT);
    s.build()
}
fn norm(s: &str) -> String {
    crate::contacts::fold(s).replace('ı', "i")
}
pub(super) fn available(folder: &Path) -> bool {
    let dir = folder.join("search");
    safe(&dir)
        && safe(&dir.join("meta.json"))
        && Index::open_in_dir(&dir)
            .is_ok_and(|i| i.schema() == schema() && i.searchable_segment_metas().is_ok())
}
pub(super) fn update(folder: &Path) -> Result<()> {
    let dir = folder.join("search");
    directory(&dir)?;
    let schema = schema();
    let db = connection(folder, true)?;
    let opened = Index::open_in_dir(&dir)
        .ok()
        .filter(|i| i.schema() == schema);
    let index = if let Some(i) = opened {
        i
    } else {
        if fs::read_dir(&dir)?.next().is_some() {
            fs::rename(
                &dir,
                folder.join(format!("index-recovery-{}", mail::random_hex(6)?)),
            )?;
            directory(&dir)?;
        }
        db.execute("INSERT OR IGNORE INTO changed SELECT key FROM messages", [])?;
        Index::create_in_dir(&dir, schema.clone())?
    };
    let key = schema.get_field("key")?;
    let thread = schema.get_field("thread")?;
    let stamp = schema.get_field("stamp")?;
    let words = schema.get_field("words")?;
    if !db.query_row("SELECT EXISTS(SELECT 1 FROM changed)", [], |r| {
        r.get::<_, bool>(0)
    })? {
        return Ok(());
    }
    let mut writer = index.writer_with_num_threads::<TantivyDocument>(1, 16_000_000)?;
    // Only this account's projection worker changes the messages table.
    let mut keys = Vec::new();
    {
        let mut q=db.prepare("SELECT c.key,m.thread,m.stamp,m.subject,m.sender,m.recipients,m.body,m.files,m.extra FROM changed c LEFT JOIN messages m ON m.key=c.key LIMIT 5000")?;
        let mut rows = q.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            writer.delete_term(T::from_field_text(key, &id));
            if let Some(t) = row.get::<_, Option<String>>(1)? {
                let ms: i64 = row.get(2)?;
                let mut text = String::new();
                for col in 3..9 {
                    text.push_str(row.get_ref(col)?.as_str()?);
                    text.push('\n');
                }
                writer
                    .add_document(doc!(key=>id.as_str(),thread=>t,stamp=>ms,words=>norm(&text)))?;
            }
            keys.push(id);
        }
    }
    writer.commit()?;
    // This short-lived writer runs on the background projection thread.
    // Dropping it early cancels compaction and leaves a segment per batch.
    writer.wait_merging_threads()?;
    let tx = db.unchecked_transaction()?;
    for k in keys {
        tx.execute("DELETE FROM changed WHERE key=?1", [k])?;
    }
    tx.commit()?;
    Ok(())
}
fn year_hits(folder: &Path, words: &[String], n: usize) -> Result<Vec<(i64, String)>> {
    let path = folder.join("search");
    anyhow::ensure!(safe(&path), "index unavailable");
    let index = Index::open_in_dir(&path)?;
    let field = index.schema().get_field("words")?;
    let thread = index.schema().get_field("thread")?;
    let searcher = index
        .reader_builder()
        .reload_policy(tantivy::ReloadPolicy::Manual)
        .try_into()
        .map(|r: tantivy::IndexReader| r.searcher())?;
    let mut clauses: Vec<(Occur, Box<dyn tantivy::query::Query>)> = vec![];
    for w in words {
        clauses.push((
            Occur::Must,
            Box::new(TermQuery::new(
                T::from_field_text(field, w),
                IndexRecordOption::Basic,
            )),
        ));
    }
    let hits = searcher.search(
        &BooleanQuery::new(clauses),
        &TopDocs::with_limit(n).order_by_fast_field::<i64>("stamp", Order::Desc),
    )?;
    let mut result = vec![];
    for (ts, addr) in hits {
        let d: TantivyDocument = searcher.doc(addr)?;
        if let Some(id) = d.get_first(thread).and_then(|v| v.as_str()) {
            result.push((ts, id.to_owned()))
        }
    }
    Ok(result)
}
pub(crate) fn hits(store: &MailStore, q: &Query, count: usize) -> Vec<String> {
    let Some(own) = store.annual.get() else {
        return vec![];
    };
    let mut terms = Vec::new();
    let mut low = 0;
    let mut high = 9999;
    use chrono::Datelike;
    for g in &q.groups {
        if g.0.len() != 1 || g.0[0].not {
            return vec![];
        }
        match &g.0[0].what {
            What::Text(text) if text.chars().all(|c| c.is_alphanumeric()) => terms.push(norm(text)),
            What::Since(crate::query::When::Day(day)) if day.ordinal() == 1 => {
                low = low.max(day.year())
            }
            What::Before(crate::query::When::Day(day)) if day.ordinal() == 1 => {
                high = high.min(day.pred_opt().unwrap_or(*day).year())
            }
            _ => return vec![],
        }
    }
    if terms.is_empty() {
        return vec![];
    }
    let root = originals::root(&store.path);
    let valid: Vec<_> = years(&root)
        .into_iter()
        .filter(|y| *y >= low && *y <= high && identity(&year_path(&root, *y), *y, own).is_ok())
        .collect();
    let n = count.clamp(50, 2000);
    let mut hits = Vec::new();
    // Bound parallel readers on machines with little memory.
    for chunk in valid.chunks(2) {
        std::thread::scope(|scope| {
            let jobs: Vec<_> = chunk
                .iter()
                .map(|y| scope.spawn(|| year_hits(&year_path(&root, *y), &terms, n)))
                .collect();
            for job in jobs {
                if let Ok(Ok(rows)) = job.join() {
                    hits.extend(rows);
                }
            }
        });
        if hits.len() >= n {
            break;
        }
    }
    hits.sort_unstable_by(|a, b| b.cmp(a));
    hits.into_iter().map(|(_, id)| id).collect()
}

// Run explicitly in release mode. Includes index opening and result hydration,
// not IMAP, full MIME parsing, nor the UI's cross-account result merging.
#[cfg(test)]
#[test]
#[ignore = "manual scale check with a million synthetic rows"]
fn benchmark_year_search() -> Result<()> {
    use std::time::Instant;
    let root = std::env::temp_dir().join(format!("maille-scale-{}", mail::random_hex(12)?));
    fs::create_dir(&root)?;
    let folder = year_path(&root, 2026);
    let db = init(&root, 2026, &owner("scale@example.org"))?;
    let mut prev = 0;
    for n in [100_000, 1_000_000] {
        let start = Instant::now();
        db.execute("WITH RECURSIVE gen(i) AS (VALUES(?1) UNION ALL SELECT i+1 FROM gen WHERE i<?2)
            INSERT INTO messages(key,thread,stamp,subject,sender,recipients,body,files,extra)
            SELECT printf('k%09d',i),printf('t%09d',i),1767225600000+i,'Sipariş '||i,'a@example.org','b@example.org',
            CASE WHEN i%1000=0 THEN 'sevkiyat adet' ELSE 'onay bekliyor' END,'fatura.pdf','' FROM gen",
            params![prev+1,n])?;
        let inserted = start.elapsed();
        for _ in 0..(n - prev) / 5000 {
            update(&folder)?;
        }
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM changed", [], |r| r.get::<_, i64>(0))?,
            0
        );
        println!(
            "rows={n} inserted={inserted:?} indexed={:?}",
            start.elapsed() - inserted
        );
        for term in ["sevkiyat", "fatura"] {
            let mut ms = Vec::new();
            let words = vec![term.to_owned()];
            for _ in 0..15 {
                let start = Instant::now();
                let hits = year_hits(&folder, &words, 20)?;
                ms.push(start.elapsed());
                assert_eq!(hits.len(), 20);
                assert_eq!(hits[0].1, format!("t{n:09}"));
                assert!(hits.windows(2).all(|w| w[0].0 > w[1].0));
            }
            ms.sort();
            println!("rows={n} term={term} median={:?} max={:?}", ms[7], ms[14]);
        }
        prev = n;
    }
    drop(db);
    fs::remove_dir_all(root)?;
    Ok(())
}
