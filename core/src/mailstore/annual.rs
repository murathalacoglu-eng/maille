//! Portable yearly stores. Only the synchronization cache knows server cursors.
use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::Read as _,
};
pub(super) mod find;
mod health;
pub use health::{ArchiveStats, YearStats};
const MAX: usize = 128 * 1024 * 1024;
#[derive(Clone, Debug)]
pub struct YearInfo {
    pub year: i32,
    pub count: i64,
    pub incomplete: i64,
    pub protected: bool,
}
#[derive(Serialize, Deserialize)]
struct Identity {
    format: u8,
    owner: String,
    year: i32,
    uuid: String,
}
fn hash(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}
fn owner(email: &str) -> String {
    hash(email.trim().to_ascii_lowercase().as_bytes())
}
fn safe(path: &Path) -> bool {
    let Ok(m) = fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !m.is_symlink()
}
fn directory(p: &Path) -> Result<()> {
    if !p.exists() {
        fs::create_dir_all(p)?
    }
    anyhow::ensure!(safe(p) && p.is_dir(), "unsafe archive directory");
    Ok(())
}
fn inflate(b: &[u8]) -> Result<Vec<u8>> {
    let mut d = zstd::stream::read::Decoder::new(b)?;
    d.window_log_max(27)?;
    let mut out = Vec::new();
    d.take(MAX as u64 + 1).read_to_end(&mut out)?;
    anyhow::ensure!(out.len() <= MAX, "oversize record");
    Ok(out)
}
fn month(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .filter(|_| ms > 0)
        .map(|d| d.format("%Y%m").to_string())
        .filter(|s| s.len() == 6)
        .unwrap_or_else(|| "000000".into())
}
fn year_path(root: &Path, year: i32) -> PathBuf {
    root.join(format!("{year:04}"))
}
fn year_number(token: &str) -> Option<i32> {
    token
        .get(..4)?
        .parse::<i32>()
        .ok()
        .filter(|v| (0..=9999).contains(v))
}
fn years(root: &Path) -> Vec<i32> {
    let mut found: Vec<_> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let f = e.file_name();
            let s = f.to_str()?;
            if s.len() == 4
                && s.bytes().all(|b| b.is_ascii_digit())
                && safe(&e.path())
                && e.path().join("messages.db").is_file()
            {
                year_number(s)
            } else {
                None
            }
        })
        .collect();
    found.sort_unstable_by(|a, b| b.cmp(a));
    found
}
fn connection(folder: &Path, create: bool) -> Result<Connection> {
    use rusqlite::OpenFlags as F;
    if create {
        directory(folder)?
    }
    let file = folder.join("messages.db");
    anyhow::ensure!(
        safe(folder) && (!file.exists() || safe(&file)),
        "invalid database path"
    );
    let db = Connection::open_with_flags(
        file,
        if create {
            F::SQLITE_OPEN_READ_WRITE | F::SQLITE_OPEN_CREATE
        } else {
            F::SQLITE_OPEN_READ_ONLY
        },
    )?;
    db.busy_timeout(Duration::from_secs(4))?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA cache_size=-2048;")?;
    Ok(db)
}
fn identity(folder: &Path, year: i32, own: &str) -> Result<Identity> {
    let p = folder.join("archive.json");
    anyhow::ensure!(
        safe(&p) && fs::metadata(&p)?.len() < 4096,
        "missing identity"
    );
    let m: Identity = serde_json::from_slice(&fs::read(p)?)?;
    anyhow::ensure!(
        m.format == 1
            && m.year == year
            && m.owner == own
            && m.uuid.len() == 32
            && m.uuid.bytes().all(|b| b.is_ascii_hexdigit()),
        "archive belongs to another account"
    );
    Ok(m)
}
fn init(root: &Path, year: i32, own: &str) -> Result<Connection> {
    let folder = year_path(root, year);
    let manifest = folder.join("archive.json");
    if manifest.exists() {
        anyhow::ensure!(folder.join("messages.db").is_file(), "missing database");
    }
    let db = connection(&folder, true)?;
    if manifest.exists() {
        let m = identity(&folder, year, own)?;
        let ok: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM metadata WHERE uuid=?1 AND owner=?2 AND year=?3)",
            params![m.uuid, own, year],
            |r| r.get(0),
        )?;
        anyhow::ensure!(ok, "archive metadata mismatch");
        return Ok(db);
    }
    db.execute_batch("PRAGMA journal_mode=DELETE; BEGIN IMMEDIATE;
 CREATE TABLE IF NOT EXISTS metadata(owner TEXT,year INTEGER,uuid TEXT PRIMARY KEY,protected INTEGER NOT NULL DEFAULT 0);
 CREATE TABLE IF NOT EXISTS messages(key TEXT PRIMARY KEY,thread TEXT NOT NULL,stamp INTEGER NOT NULL,subject TEXT,sender TEXT,recipients TEXT,body TEXT,files TEXT,extra TEXT,payload BLOB,wire TEXT,digest BLOB,local INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID;
 CREATE INDEX IF NOT EXISTS by_date ON messages(stamp DESC,key);
 CREATE INDEX IF NOT EXISTS by_thread ON messages(thread);
 CREATE INDEX IF NOT EXISTS by_wire ON messages(wire);
 CREATE TABLE IF NOT EXISTS originals(name TEXT PRIMARY KEY,compressed BLOB) WITHOUT ROWID;
 CREATE TABLE IF NOT EXISTS cache(key TEXT PRIMARY KEY,bytes BLOB NOT NULL) WITHOUT ROWID;
 CREATE TABLE IF NOT EXISTS changed(key TEXT PRIMARY KEY) WITHOUT ROWID;
 CREATE TRIGGER IF NOT EXISTS dirty_i AFTER INSERT ON messages BEGIN INSERT INTO changed VALUES(NEW.key) ON CONFLICT DO NOTHING; END;
 CREATE TRIGGER IF NOT EXISTS dirty_u AFTER UPDATE ON messages BEGIN INSERT INTO changed VALUES(NEW.key) ON CONFLICT DO NOTHING; END;
 CREATE TRIGGER IF NOT EXISTS dirty_d AFTER DELETE ON messages BEGIN INSERT OR IGNORE INTO changed VALUES(OLD.key); END;")?;
    db.execute("INSERT INTO metadata(owner,year,uuid) SELECT ?1,?2,?3 WHERE NOT EXISTS(SELECT 1 FROM metadata)",params![own,year,mail::random_hex(16)?])?;
    let uuid: String = db.query_row(
        "SELECT uuid FROM metadata WHERE owner=?1 AND year=?2",
        params![own, year],
        |r| r.get(0),
    )?;
    db.execute_batch("COMMIT;")?;
    let m = Identity {
        format: 1,
        owner: own.into(),
        year,
        uuid,
    };
    let temp = folder.join(format!("{}.tmp", mail::random_hex(8)?));
    fs::write(&temp, serde_json::to_vec_pretty(&m)?)?;
    if let Err(e) = fs::rename(&temp, &manifest) {
        let _ = fs::remove_file(&temp);
        if !manifest.exists() {
            return Err(e.into());
        }
    }
    Ok(db)
}
fn folder_for_wire(root: &Path, name: &str) -> Result<PathBuf> {
    anyhow::ensure!(
        name.len() == 79
            && name.starts_with('y')
            && name[1..].bytes().all(|b| b.is_ascii_hexdigit())
            && name[1..15].bytes().all(|b| b.is_ascii_digit()),
        "invalid reference"
    );
    Ok(year_path(
        root,
        year_number(&name[1..]).context("bad year")?,
    ))
}
fn external(folder: &Path, name: &str) -> PathBuf {
    folder
        .join("attachments")
        .join(&name[5..7])
        .join(format!("{}.mime.zst", &name[15..]))
}
pub(super) fn wire(root: &Path, name: &str) -> Result<Vec<u8>> {
    let folder = folder_for_wire(root, name)?;
    let db = connection(&folder, false)?;
    read_wire(&db, &folder, name)
}
fn read_wire(db: &Connection, folder: &Path, name: &str) -> Result<Vec<u8>> {
    let data: Option<Vec<u8>> = db.query_row(
        "SELECT compressed FROM originals WHERE name=?1",
        [name],
        |r| r.get(0),
    )?;
    let packed = if let Some(v) = data {
        v
    } else {
        let p = external(&folder, name);
        anyhow::ensure!(
            safe(&p)
                && safe(p.parent().unwrap())
                && safe(&folder.join("attachments"))
                && fs::metadata(&p)?.len() <= MAX as u64 + 1024 * 1024,
            "missing attachment"
        );
        fs::read(p)?
    };
    let raw = inflate(&packed)?;
    anyhow::ensure!(hash(&raw) == name[15..], "bad checksum");
    Ok(raw)
}
pub(super) fn save_wire(root: &Path, own: &str, token: &str, raw: &[u8]) -> Result<String> {
    let name = format!("y{token}");
    let folder = folder_for_wire(root, &name)?;
    anyhow::ensure!(raw.len() <= MAX, "original too large");
    let db = init(root, year_number(token).unwrap(), own)?;
    if db
        .query_row("SELECT 1 FROM originals WHERE name=?1", [&name], |_| Ok(()))
        .optional()?
        .is_some()
        && wire(root, &name).is_ok()
    {
        return Ok(name);
    }
    let packed = zstd::bulk::compress(raw, 2)?;
    if crate::mime::needs_bundle(raw) {
        let p = external(&folder, &name);
        directory(&folder.join("attachments"))?;
        directory(p.parent().unwrap())?;
        if p.exists()
            && !fs::read(&p)
                .ok()
                .and_then(|b| inflate(&b).ok())
                .is_some_and(|v| v == raw)
        {
            fs::rename(
                &p,
                p.with_extension(format!("{}.damaged", mail::random_hex(8)?)),
            )?;
        }
        if !p.exists() {
            originals::publish_file(name.clone(), p, &packed)?;
        }
        db.execute("INSERT OR REPLACE INTO originals VALUES(?1,NULL)", [&name])?;
    } else {
        db.execute(
            "INSERT OR REPLACE INTO originals VALUES(?1,?2)",
            params![name, packed],
        )?;
    }
    Ok(name)
}
pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS year_account(owner TEXT PRIMARY KEY);
 CREATE TABLE IF NOT EXISTS year_books(year INTEGER PRIMARY KEY,uuid TEXT UNIQUE,protected INTEGER DEFAULT 0,imported INTEGER DEFAULT 0);
 CREATE TABLE IF NOT EXISTS year_links(thread TEXT,key TEXT,year INTEGER,PRIMARY KEY(thread,key));
 CREATE INDEX IF NOT EXISTS year_links_by_year ON year_links(year);
 CREATE INDEX IF NOT EXISTS year_links_by_key ON year_links(key);
 CREATE INDEX IF NOT EXISTS year_data_keys ON contents(data) WHERE typeof(data)='text';
 CREATE INDEX IF NOT EXISTS year_html_keys ON contents(html) WHERE typeof(html)='blob';
 CREATE TABLE IF NOT EXISTS year_queue(seq INTEGER PRIMARY KEY AUTOINCREMENT,thread TEXT UNIQUE,kind INTEGER);")?;
    for (name, event, condition) in [
        ("year_insert", "INSERT ON contents", "1"),
        ("year_update", "UPDATE OF opened_ms ON contents", "1"),
        ("year_wire", "INSERT ON originals", "1"),
        (
            "year_labels",
            "UPDATE OF labels,unread,starred ON threads",
            "(NEW.labels<>OLD.labels OR NEW.unread<>OLD.unread OR NEW.starred<>OLD.starred) AND EXISTS(SELECT 1 FROM contents WHERE thread=NEW.rowid)",
        ),
    ] {
        let id = if name == "year_labels" {
            "NEW.id"
        } else {
            "(SELECT id FROM threads WHERE rowid=NEW.thread)"
        };
        db.execute_batch(&format!("CREATE TRIGGER IF NOT EXISTS {name} AFTER {event} WHEN EXISTS(SELECT 1 FROM year_account) AND {condition} BEGIN DELETE FROM year_queue WHERE thread={id}; INSERT INTO year_queue(thread,kind) VALUES({id},0); END;"))?;
    }
    Ok(())
}

pub(super) fn cache_key(key: &str) -> bool {
    key.len() == 69
        && key.starts_with('a')
        && key[1..].bytes().all(|c| c.is_ascii_hexdigit())
        && year_number(&key[1..]).is_some()
}
pub(super) fn register(db: &Connection, path: &Path) -> Result<()> {
    use rusqlite::{
        functions::FunctionFlags,
        types::{Value, ValueRef},
    };
    let root = originals::root(path);
    db.create_scalar_function(
        "year_pack",
        3,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |ctx| {
            let (data, html) = match ctx.get_raw(0) {
                ValueRef::Blob(b) => (b, false),
                ValueRef::Text(b) => (b, true),
                _ => return Ok(Value::Null),
            };
            let ts: i64 = ctx.get(1)?;
            let owner: String = ctx.get(2)?;
            let year = year_number(&month(ts)).unwrap_or(0);
            let key = format!("a{year:04}{}", hash(data));
            let result = (|| -> Result<()> {
                anyhow::ensure!(data.len() <= MAX, "too large");
                let cache = init(&root, year, &owner)?;
                cache.execute(
                    "INSERT OR IGNORE INTO cache VALUES(?1,?2)",
                    params![key, zstd::bulk::compress(data, 1)?],
                )?;
                Ok(())
            })();
            if result.is_err() {
                // Keep this message readable if the portable store is being
                // copied or cannot be opened. The projection queue can retry.
                eprintln!("maille: annual body temporarily kept in live database");
                return Ok(if html {
                    Value::Text(String::from_utf8_lossy(data).into_owned())
                } else {
                    Value::Blob(data.to_vec())
                });
            }
            Ok(if html {
                Value::Blob(key.into_bytes())
            } else {
                Value::Text(key)
            })
        },
    )?;
    Ok(())
}
pub(super) fn cached(db: &Path, key: &str) -> Option<Vec<u8>> {
    if !cache_key(key) {
        return None;
    }
    let folder = year_path(&originals::root(db), year_number(&key[1..])?);
    let conn = connection(&folder, false).ok()?;
    let blob: Vec<u8> = conn
        .query_row("SELECT bytes FROM cache WHERE key=?1", [key], |r| r.get(0))
        .ok()?;
    let data = inflate(&blob).ok()?;
    (hash(&data) == key[5..]).then_some(data)
}
pub(super) fn release(tx: &Transaction, path: &Path, key: &str) -> Result<()> {
    if cache_key(key)
        && !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM contents WHERE (typeof(data)='text' AND data=?1) OR (typeof(html)='blob' AND html=?2))",
            params![key, key.as_bytes()],
            |r| r.get::<_, bool>(0),
        )?
    {
        let folder = year_path(&originals::root(path), year_number(&key[1..]).unwrap());
        if folder.join("messages.db").is_file() {
            connection(&folder, true)?.execute("DELETE FROM cache WHERE key=?1", [key])?;
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    summary: Summary,
    content: Content,
    html: Option<String>,
}
struct Pending {
    key: String,
    year: i32,
    stamp: i64,
    subject: String,
    sender: String,
    recipients: String,
    body: String,
    files: String,
    extra: String,
    payload: Vec<u8>,
    wire: Option<String>,
    digest: Option<Vec<u8>>,
}
fn people(h: &Header) -> String {
    h.to.iter()
        .chain(&h.cc)
        .chain(&h.bcc)
        .map(|p| format!("{} {}", p.name, p.address))
        .collect::<Vec<_>>()
        .join(" ")
}
fn serialize_part(
    summary: &Summary,
    content: Content,
    html: Option<String>,
    wire: Option<(String, Vec<u8>, String)>,
) -> Result<Pending> {
    let h = &content.header;
    let key = h.key.clone();
    let stamp = if h.date_ms == 0 {
        summary.timestamp_ms
    } else {
        h.date_ms
    };
    let mut row = summary.clone();
    row.timestamp_ms = stamp;
    row.message_count = 1;
    row.sender = h.from.name.clone();
    row.sender_address = h.from.address.clone();
    row.message_ids = vec![h.message_id.clone()];
    row.message_labels = vec![row.labels.clone()];
    row.has_attachments = Some(!h.attachments.is_empty());
    row.people.clear();
    row.shapes.clear();
    let body = content
        .body
        .iter()
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let body = if body.trim().is_empty() {
        html.as_deref()
            .map(crate::signature::to_text)
            .unwrap_or(body)
    } else {
        body
    };
    row.snippet = body.chars().take(220).collect();
    let files = h
        .attachments
        .iter()
        .map(|a| a.name.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let sender = format!("{} {}", h.from.name, h.from.address);
    let recipients = people(h);
    let year = wire
        .as_ref()
        .and_then(|w| year_number(w.0.strip_prefix('y')?))
        .or_else(|| year_number(&month(stamp)))
        .unwrap_or(0);
    let (wire, digest, extra) = match wire {
        Some((a, b, c)) => (Some(a), Some(b), c),
        None => (None, None, String::new()),
    };
    let payload = zstd::bulk::compress(
        &serde_json::to_vec(&Snapshot {
            summary: row,
            content,
            html,
        })?,
        2,
    )?;
    Ok(Pending {
        key,
        year,
        stamp,
        subject: summary.subject.clone(),
        sender,
        recipients,
        body,
        files,
        extra,
        payload,
        wire,
        digest,
    })
}
fn snapshot(db: &Connection, id: &str) -> Result<Vec<Pending>> {
    if mail::is_message_row(id) {
        return Ok(vec![]);
    }
    let Some(kept) = stored_thread(db, id)? else {
        return Ok(vec![]);
    };
    let Some((data, html)) = db
        .query_row(
            "SELECT data,html FROM loaded_contents WHERE thread=?1",
            [kept.rowid],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Option<String>>(1)?)),
        )
        .optional()?
    else {
        return Ok(vec![]);
    };
    let mut content: Content = serde_json::from_slice(&data)?;
    let mut wire = db
        .prepare_cached("SELECT name,digest,extra FROM originals WHERE thread=?1 AND message=?2")?;
    let mut result = Vec::new();
    let mut push = |c: Content, h: Option<String>| -> Result<()> {
        if c.header.draft || c.header.key.is_empty() {
            return Ok(());
        }
        let source = wire
            .query_row(params![kept.rowid, c.header.key], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?;
        result.push(serialize_part(&kept.summary, c, h, source)?);
        Ok(())
    };
    let other = std::mem::take(&mut content.earlier)
        .into_iter()
        .chain(std::mem::take(&mut content.aside));
    for m in other {
        push(
            Content {
                header: m.header,
                body: m.blocks,
                latest_sender: m.sender,
                latest_snippet: m.snippet,
                reply: content.reply.clone(),
                reply_all: content.reply_all.clone(),
                ..Default::default()
            },
            m.html.as_deref().map(str::to_string),
        )?;
    }
    push(content, html)?;
    Ok(result)
}

type RecordBatch = BTreeMap<i32, Vec<(String, Pending)>>;

// Keep cross-database lock order independent. First read a bounded batch
// of snapshots, then commit once per year, finally acknowledge the live queue.
fn flush_records(root: &Path, own: &str, pending: &mut RecordBatch) -> Result<()> {
    for (year, rows) in std::mem::take(pending) {
        let mut db = init(root, year, own)?;
        let tx = db.transaction()?;
        for (id, r) in rows {
            tx.prepare_cached("INSERT INTO messages(key,thread,stamp,subject,sender,recipients,body,files,extra,payload,wire,digest) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
                    ON CONFLICT(key) DO UPDATE SET thread=excluded.thread,stamp=excluded.stamp,subject=excluded.subject,
                    sender=excluded.sender,recipients=excluded.recipients,body=excluded.body,files=excluded.files,
                    extra=CASE WHEN excluded.wire IS NOT NULL THEN excluded.extra ELSE messages.extra END,
                    payload=excluded.payload,wire=coalesce(excluded.wire,messages.wire),digest=coalesce(excluded.digest,messages.digest)")?.execute(
                    params![r.key,id,r.stamp,r.subject,r.sender,r.recipients,r.body,r.files,r.extra,r.payload,r.wire,r.digest])?;
        }
        tx.commit()?;
    }
    Ok(())
}

fn retain(tx: &Transaction, id: &str) -> Result<bool> {
    Ok(tx.query_row("SELECT EXISTS(SELECT 1 FROM year_links l JOIN year_books b ON b.year=l.year WHERE thread=?1 AND b.protected=1)",[id],|r|r.get(0))?)
}
pub(super) fn deleted(tx: &Transaction, id: &str) -> Result<()> {
    if tx.query_row("SELECT EXISTS(SELECT 1 FROM year_account)", [], |r| {
        r.get::<_, bool>(0)
    })? {
        tx.execute("DELETE FROM year_queue WHERE thread=?1", [id])?;
        tx.execute("INSERT INTO year_queue(thread,kind) VALUES(?1,1)", [id])?;
    }
    Ok(())
}
pub(super) fn protected(tx: &Transaction, id: &str) -> Result<bool> {
    retain(tx, id)
}

impl MailStore {
    pub fn start_years(
        self: &Arc<Self>,
        email: &str,
        contacts: Option<std::sync::Weak<crate::contacts::Contacts>>,
    ) {
        if let Some(book) = contacts {
            let _ = self.year_contacts.set(book);
        }
        if email.is_empty() || self.annual.set(owner(email)).is_err() {
            return;
        }
        let weak = Arc::downgrade(self);
        let _ = std::thread::Builder::new()
            .name("maille-years".into())
            .spawn(move || {
                let mut tick = 0usize;
                let mut last_index = Instant::now();
                let mut last_scan = Instant::now();
                let mut last_sidebar = Instant::now();
                let mut more_masks = true;
                let mut changed = HashSet::new();
                loop {
                    let Some(db) = weak.upgrade() else { break };
                    if db.closed.load(Ordering::SeqCst) {
                        break;
                    }
                    let result = (|| -> Result<usize> {
                        if tick == 0 {
                            db.annual_open()?;
                        }
                        if more_masks || last_sidebar.elapsed() >= Duration::from_secs(1) {
                            more_masks = db.refresh_presence().unwrap_or(false);
                            last_sidebar = Instant::now();
                        }
                        if tick == 0 || last_scan.elapsed() >= Duration::from_secs(24) {
                            last_scan = Instant::now();
                            db.discover_years(&mut changed)?;
                        }
                        let count = db.year_batch(&mut changed)?;
                        if last_index.elapsed() >= Duration::from_secs(5)
                            || (count == 0 && !changed.is_empty())
                        {
                            let root = originals::root(&db.path);
                            for year in changed.drain() {
                                if find::update(&year_path(&root, year)).is_err() {
                                    eprintln!("maille: year index update deferred");
                                }
                            }
                            last_index = Instant::now();
                        }
                        Ok(count)
                    })();
                    drop(db);
                    if result.is_ok() {
                        tick = tick.wrapping_add(1);
                    }
                    let delay = match result {
                        Ok(0) if more_masks => 30,
                        Ok(0) => 2000,
                        Ok(_) => 30,
                        Err(_) => {
                            eprintln!("maille: annual archive needs a retry");
                            5000
                        }
                    };
                    std::thread::sleep(Duration::from_millis(delay));
                }
            });
    }
    fn annual_open(&self) -> Result<()> {
        let own = self.annual.get().context("account not set")?.clone();
        let root = originals::root(&self.path);
        directory(&root)?;
        self.write(move|tx|{
            let stored:Option<String>=tx.query_row("SELECT owner FROM year_account",[],|r|r.get(0)).optional()?;
            if let Some(stored)=stored{anyhow::ensure!(stored==own,"wrong account");}
            else {
                tx.execute("INSERT INTO year_account VALUES(?1)",[own])?;
                tx.execute("INSERT OR IGNORE INTO year_queue(thread,kind) SELECT id,0 FROM threads JOIN contents ON contents.thread=threads.rowid",[])?;
            }
            Ok(())
        })
    }

    fn year_batch(&self, changed: &mut HashSet<i32>) -> Result<usize> {
        let root = originals::root(&self.path);
        let own = self.annual.get().context("missing account")?;
        let jobs = self.read(|db| {
            let mut q =
                db.prepare_cached("SELECT seq,thread,kind FROM year_queue ORDER BY seq LIMIT 32")?;
            Ok(q.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?)
        })?;
        let mut completed = Vec::new();
        let mut records_by_year = RecordBatch::new();
        let mut buffered = 0usize;
        for (seq, id, kind) in jobs {
            let mut links = Vec::new();
            if kind == 1 {
                let years = self.read(|db| {
                    let mut q =
                        db.prepare_cached("SELECT DISTINCT year FROM year_links WHERE thread=?1")?;
                    Ok(q.query_map([&id], |r| r.get::<_, i32>(0))?
                        .collect::<rusqlite::Result<Vec<_>>>()?)
                })?;
                for year in years {
                    let folder = year_path(&root, year);
                    if !folder.join("messages.db").exists() {
                        continue;
                    }
                    let mut db = init(&root, year, own)?;
                    let tx = db.transaction()?;
                    let protected: bool =
                        tx.query_row("SELECT protected FROM metadata", [], |r| r.get(0))?;
                    if protected {
                        tx.execute("UPDATE messages SET local=1 WHERE thread=?1", [&id])?;
                    } else {
                        let mut q=tx.prepare("SELECT wire FROM messages WHERE thread=?1 AND wire IS NOT NULL AND local=0")?;
                        let names = q
                            .query_map([&id], |r| r.get::<_, String>(0))?
                            .collect::<rusqlite::Result<Vec<_>>>()?;
                        drop(q);
                        tx.execute("DELETE FROM messages WHERE thread=?1 AND local=0", [&id])?;
                        for name in names {
                            if tx.execute("DELETE FROM originals WHERE name=?1 AND NOT EXISTS(SELECT 1 FROM messages WHERE wire=?1)",[&name])?!=0 && folder_for_wire(&root,&name).is_ok_and(|f| f==folder){
                                let file=external(&folder,&name);
                                if safe(&folder.join("attachments"))&&safe(file.parent().unwrap())&&safe(&file){let _=fs::remove_file(file);}
                            }
                        }
                    }
                    tx.commit()?;
                    changed.insert(year);
                }
            } else {
                let records = self.read(|db| snapshot(db, &id))?;
                for mut r in records {
                    // A legacy EML can still be the HTML source of the live cache.
                    // Keep it in place and make the copied year self-contained.
                    if r.wire.as_ref().is_some_and(|n| !n.starts_with('y')) {
                        if let Some(raw) = self.original(&r.key) {
                            let digest = Sha256::digest(&raw);
                            let name = originals::publish_at(
                                &self.path,
                                &raw,
                                &digest,
                                Some(own),
                                || r.stamp,
                            )?;
                            r.year = year_number(&name[1..]).unwrap_or(r.year);
                            r.wire = Some(name);
                        } else {
                            r.wire = None;
                            r.digest = None;
                        }
                    }
                    let year = r.year;
                    buffered += r.body.len()
                        + r.payload.len()
                        + r.extra.len()
                        + r.files.len()
                        + r.subject.len()
                        + r.recipients.len();
                    links.push((r.key.clone(), year));
                    records_by_year
                        .entry(year)
                        .or_default()
                        .push((id.clone(), r));
                    if buffered >= 4 * 1024 * 1024 {
                        flush_records(&root, own, &mut records_by_year)?;
                        buffered = 0;
                    }
                    changed.insert(year);
                }
            }
            completed.push((seq, id, links));
        }
        flush_records(&root, own, &mut records_by_year)?;
        let n = completed.len();
        if n > 0 {
            self.write(move |tx| {
                for (seq, id, links) in completed {
                    tx.execute("DELETE FROM year_queue WHERE seq=?1", [seq])?;
                    for (key, year) in links {
                        tx.execute(
                            "INSERT OR REPLACE INTO year_links VALUES(?1,?2,?3)",
                            params![id, key, year],
                        )?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(n)
    }

    fn discover_years(&self, changed: &mut HashSet<i32>) -> Result<()> {
        let own = self.annual.get().context("missing account")?;
        let root = originals::root(&self.path);
        let mut status = Vec::new();
        for year in years(&root) {
            let folder = year_path(&root, year);
            let Ok(m) = identity(&folder, year, own) else {
                continue;
            };
            let Ok(db) = init(&root, year, own) else {
                continue;
            };
            let uuid = m.uuid;
            let known = self.read(|db| {
                Ok(db
                    .query_row("SELECT uuid FROM year_books WHERE year=?1", [year], |r| {
                        r.get::<_, String>(0)
                    })
                    .optional()?)
            })?;
            let native = self.read(|db| {
                Ok(db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM year_links WHERE year=?1)",
                    [year],
                    |r| r.get::<_, bool>(0),
                )?)
            })?;
            let (count, incomplete): (i64, i64) = db.query_row(
                "SELECT count(*),count(*)-count(wire) FROM messages",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if known.as_deref() != Some(&uuid) {
                let copied = count > 0 && (!native || known.is_some());
                if copied {
                    let checked: String =
                        db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
                    if checked != "ok" {
                        continue;
                    }
                    // A portable archive may arrive before its attachments. Keep
                    // it untouched and retry the import until all bundles exist.
                    if self.validate_copy(&root, &db, year).is_err() {
                        eprintln!("maille: copied year {year} is incomplete or damaged");
                        continue;
                    }
                    // Persist an interrupted restore even if only part of its links made it.
                    self.write(move |tx|{
                        tx.execute("INSERT OR REPLACE INTO year_books(year,uuid,protected,imported) VALUES(?1,?2,1,1)",params![year,format!("pending-{year}")])?;
                        Ok(())
                    })?;
                    if self.import_year(&root, &db, year).is_err() {
                        continue;
                    }
                    db.execute("UPDATE metadata SET protected=1", [])?;
                }
                let protected: bool =
                    db.query_row("SELECT protected FROM metadata", [], |r| r.get(0))?;
                self.write(move|tx|{
                    tx.execute("INSERT OR REPLACE INTO year_books(year,uuid,protected,imported) VALUES(?1,?2,?3,?4)",params![year,uuid,protected,copied])?;
                    Ok(())
                })?;
                changed.insert(year);
            }
            let protected: bool =
                db.query_row("SELECT protected FROM metadata", [], |r| r.get(0))?;
            if !find::available(&folder)
                || db.query_row("SELECT EXISTS(SELECT 1 FROM changed)", [], |r| {
                    r.get::<_, bool>(0)
                })?
            {
                changed.insert(year);
            }
            status.push(YearInfo {
                year,
                count,
                incomplete,
                protected,
            });
        }
        *locked(&self.year_status) = status;
        Ok(())
    }
    fn validate_copy(&self, root: &Path, db: &Connection, year: i32) -> Result<()> {
        // Verify before attaching the first message. In particular, a valid SQLite
        // file does not imply that the separate attachment directory arrived.
        let mut cursor = String::new();
        let mut select = db.prepare(
            "SELECT key,thread,payload,wire,digest FROM messages WHERE key>?1 ORDER BY key LIMIT 1",
        )?;
        loop {
            anyhow::ensure!(!self.closed.load(Ordering::SeqCst), "closed");
            let row = select
                .query_row([&cursor], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Vec<u8>>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, Option<Vec<u8>>>(4)?,
                    ))
                })
                .optional()?;
            let Some((key, id, data, name, digest)) = row else {
                break;
            };
            let record: Snapshot = serde_json::from_slice(&inflate(&data)?)?;
            anyhow::ensure!(
                record.summary.id == id
                    && !id.is_empty()
                    && record.content.header.key == key
                    && !record.content.header.draft,
                "invalid row"
            );
            if let Some(name) = name {
                anyhow::ensure!(
                    folder_for_wire(root, &name)? == year_path(root, year),
                    "wrong folder"
                );
                let raw = read_wire(db, &year_path(root, year), &name)?;
                anyhow::ensure!(
                    digest.as_deref() == Some(Sha256::digest(&raw).as_slice()),
                    "invalid original"
                );
            }
            cursor = key;
        }
        Ok(())
    }
    fn import_year(&self, _root: &Path, db: &Connection, year: i32) -> Result<()> {
        let mut cursor = String::new();
        let mut last = i64::MAX;
        loop {
            anyhow::ensure!(!self.closed.load(Ordering::SeqCst), "closed");
            let mut q=db.prepare("SELECT key,thread,payload,wire,digest,stamp,extra FROM messages WHERE stamp<=?2 AND (stamp<?2 OR key>?1) ORDER BY stamp DESC,key LIMIT 8")?;
            let records = q
                .query_map(params![cursor, last], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Vec<u8>>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, Option<Vec<u8>>>(4)?,
                        r.get::<_, i64>(5)?,
                        r.get::<_, String>(6)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            if records.is_empty() {
                break;
            }
            let mut people = Vec::new();
            for (key, id, blob, wire_name, digest, stamp, extra) in records {
                last = stamp;
                cursor = key.clone();
                let snapshot: Snapshot = serde_json::from_slice(&inflate(&blob)?)?;
                anyhow::ensure!(
                    snapshot.summary.id == id
                        && !id.is_empty()
                        && snapshot.content.header.key == key
                        && !snapshot.content.header.draft,
                    "invalid archive row"
                );
                let h = &snapshot.content.header;
                if !snapshot.summary.labels.iter().any(|l| l == "SPAM") {
                    people.push(mail::Met {
                        from: h.from.clone(),
                        to: h.to.clone(),
                        cc: h.cc.iter().chain(&h.bcc).cloned().collect(),
                        timestamp_ms: h.date_ms,
                        sent: snapshot.summary.labels.iter().any(|l| l == "SENT"),
                    });
                }
                self.write(move|tx|{
                    let known=stored_thread(tx,&id)?;
                    let rowid=match known{
                        Some(existing)=>existing.rowid,
                        None=>{
                          let n=put_thread(tx,&snapshot.summary,None)?;
                          let all=mailboxes(tx)?;
                          place(tx,n,&snapshot.summary,&all)?;
                          n
                        }
                    };
                    let old=tx.query_row("SELECT data,html FROM loaded_contents WHERE thread=?1",[rowid],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,Option<String>>(1)?))).optional()?;
                    if let Some((data,html))=old{
                        let mut kept:Content=serde_json::from_slice(&data)?;
                        if !originals::headers(&kept).any(|h|h.key==key){
                            let incoming=snapshot.content;
                            kept.earlier.push(Earlier{header:incoming.header,sender:incoming.latest_sender,snippet:incoming.latest_snippet,blocks:incoming.body,html:snapshot.html.map(Into::into),expanded:false});
                            kept.earlier.sort_by_key(|e|e.header.date_ms);
                            tx.execute("UPDATE threads SET message_count=max(message_count,?1) WHERE rowid=?2",params![originals::headers(&kept).count() as i64,rowid])?;
                            put_content(tx,&id,&kept,html.as_deref())?;
                        }
                    }else{put_content(tx,&id,&snapshot.content,snapshot.html.as_deref())?;}
                    if let (Some(name),Some(digest))=(wire_name,digest){
                       tx.execute("INSERT OR IGNORE INTO originals(thread,message,name,digest,extra) VALUES(?1,?2,?3,?4,?5)",params![rowid,key,name,digest,extra])?;
                       index(tx,rowid)?;
                    }
                    tx.execute("INSERT OR REPLACE INTO year_links VALUES(?1,?2,?3)",params![id,key,year])?;
                    Ok(())
                })?;
            }
            if let Some(book) = self.year_contacts.get().and_then(|b| b.upgrade()) {
                book.learn(&people);
            }
        }
        Ok(())
    }
    pub fn years(&self) -> Vec<YearInfo> {
        locked(&self.year_status).clone()
    }
    pub fn protect_year(&self, year: i32, enabled: bool) -> Result<()> {
        let own = self.annual.get().context("missing account")?;
        let root = originals::root(&self.path);
        let folder = year_path(&root, year);
        identity(&folder, year, own)?;
        let db = init(&root, year, own)?;
        db.execute("UPDATE metadata SET protected=?1", [enabled])?;
        self.write(move|tx|{
           tx.execute("UPDATE year_books SET protected=?1 WHERE year=?2",params![enabled,year])?;
           if enabled{
              tx.execute("INSERT OR IGNORE INTO eml_work(thread) SELECT t.rowid FROM year_links l JOIN threads t ON t.id=l.thread JOIN eml_deferred d ON d.thread=t.rowid WHERE l.year=?1",[year])?;
              tx.execute("DELETE FROM eml_deferred WHERE thread IN(SELECT t.rowid FROM year_links l JOIN threads t ON t.id=l.thread WHERE l.year=?1)",[year])?;
           }
           Ok(())
        })?;
        if let Some(y) = locked(&self.year_status)
            .iter_mut()
            .find(|y| y.year == year)
        {
            y.protected = enabled;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mail::Provider, testing::Fake};
    fn fresh(email: &str) -> Arc<MailStore> {
        let db = MailStore::temp();
        db.annual.set(owner(email)).unwrap();
        db.annual_open().unwrap();
        db.start_archive(false);
        db
    }
    fn copy_folder(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for file in fs::read_dir(src).unwrap().flatten() {
            if file.file_name() == "search" {
                continue;
            }
            let path = dst.join(file.file_name());
            if file.path().is_dir() {
                copy_folder(&file.path(), &path)
            } else {
                fs::copy(file.path(), path).unwrap();
            }
        }
    }
    #[test]
    fn archive_round_trip_and_mirror() {
        let db = fresh("me@example.org");
        let fake = Fake::new("me@example.org");
        fake.add(Fake::thread("a", &["INBOX"], now_ms() - 1000));
        page(&*fake, &db, View::Inbox, None, None, 10).unwrap();
        let msgs = fake.thread("a").unwrap();
        let key = msgs[0].key.clone();
        let raw=b"From: a@example.org\r\nSubject: Hello\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=x\r\n\r\n--x\r\nContent-Type: text/plain\r\n\r\nHello\r\n--x\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Disposition: attachment; filename=\"readme.txt\"\r\n\r\nattachmentneedle\r\n--x--\r\n";
        fake.originals
            .lock()
            .unwrap()
            .insert(key.clone(), raw.to_vec());
        db.keep_thread("a", msgs).unwrap();
        assert!(db.fetch_original(&*fake).unwrap());
        assert_eq!(db.original(&key).as_deref(), Some(raw.as_slice()));
        let mut changed = HashSet::new();
        assert!(db.year_batch(&mut changed).unwrap() > 0);
        db.discover_years(&mut changed).unwrap();
        let y = db
            .years()
            .into_iter()
            .find(|e| e.count == 1)
            .expect("missing year");
        assert_eq!(y.incomplete, 0);
        let folder = year_path(&originals::root(&db.path), y.year);
        find::update(&folder).unwrap();
        let q = Query::parse("attachmentneedle").unwrap();
        assert_eq!(find::hits(&db, &q, 10), ["a"]);
        assert_eq!(db.search(&q, 10, |_| None).unwrap().len(), 1);
        let stats = db.verify_archive().unwrap();
        assert_eq!(stats.years[0].originals, 1);
        assert!(stats.years[0].bytes > 0);
        let broken = fresh("me@example.org");
        let copy = year_path(&originals::root(&broken.path), y.year);
        copy_folder(&folder, &copy);
        let filename: String = connection(&copy, false)
            .unwrap()
            .query_row(
                "SELECT name FROM originals WHERE compressed IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        fs::write(external(&copy, &filename), b"bad data").unwrap();
        broken.discover_years(&mut changed).unwrap();
        assert!(broken.verify_archive().is_err());
        assert!(broken.years().is_empty());
        assert!(broken.thread("a").unwrap().is_none());
        for email in ["other@example.org", "me@example.org"] {
            let other = fresh(email);
            copy_folder(&folder, &year_path(&originals::root(&other.path), y.year));
            other.discover_years(&mut changed).unwrap();
            if email.starts_with("other") {
                assert!(other.years().is_empty());
                continue;
            }
            assert!(other.years()[0].protected);
            assert_eq!(other.search(&q, 10, |_| None).unwrap().len(), 1);
            other.year_batch(&mut changed).unwrap();
            other.discover_years(&mut changed).unwrap();
            assert_eq!(other.years()[0].count, 1);
            assert_eq!(other.original(&key).as_deref(), Some(raw.as_slice()));
            other
                .write(|tx| {
                    deleted(tx, "a")?;
                    delete_thread(tx, "a")
                })
                .unwrap();
            other.year_batch(&mut changed).unwrap();
            assert!(other.original(&key).is_some());
        }
        db.protect_year(y.year, true).unwrap();
        db.protect_year(y.year, false).unwrap();
        db.write(|tx| {
            deleted(tx, "a")?;
            delete_thread(tx, "a")
        })
        .unwrap();
        db.year_batch(&mut changed).unwrap();
        db.discover_years(&mut changed).unwrap();
        assert_eq!(db.years().iter().map(|y| y.count).sum::<i64>(), 0);
    }
    #[test]
    fn history_without_scrolling() {
        let db = fresh("me@example.org");
        db.set_window(Window::Everything).unwrap();
        let fake = Fake::new("me@example.org");
        for i in 0..125 {
            let id = format!("old{i}");
            let date = chrono::NaiveDate::from_ymd_opt(2025 - i / 25, 6, (i % 25 + 1) as u32)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp_millis();
            fake.add(Fake::thread(&id, &["INBOX"], date));
            let key = fake.thread(&id).unwrap()[0].key.clone();
            fake.originals.lock().unwrap().insert(
                key,
                format!("From: a@example.org\r\nSubject: {id}\r\n\r\nHello {i}").into_bytes(),
            );
        }
        let mut changed = HashSet::new();
        fake.fill_page.store(17, Ordering::SeqCst);
        let job = Backfill::start(
            fake.clone(),
            db.clone(),
            Pace {
                pause: Duration::from_millis(1),
                longest_wait: Duration::from_millis(10),
                daily_bytes: None,
            },
        );
        let until = Instant::now() + Duration::from_secs(90);
        while job.progress().running && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        let progress = job.progress();
        job.stop();
        assert!(progress.done, "{progress:?}");
        assert_eq!(progress.originals_pending, 0);
        assert_eq!(progress.without_messages, 0, "{progress:?}");
        assert!(db.thread("old124").unwrap().unwrap().loaded);
        while db.year_batch(&mut changed).unwrap() > 0 {}
        db.discover_years(&mut changed).unwrap();
        let years = db.years();
        assert_eq!(years.iter().map(|y| y.count).sum::<i64>(), 125, "{years:?}");
        assert_eq!(
            years.iter().map(|y| y.incomplete).sum::<i64>(),
            0,
            "{years:?}"
        );
        assert_eq!(
            years.iter().filter(|y| y.count == 25).count(),
            5,
            "{years:?}"
        );
    }
    #[test]
    fn localized_operators() {
        for input in [
            "yıl:2025",
            "kimden:selin",
            "kime:ipek",
            "ek:pdf",
            "konu:fatura",
            "boyut:>5MB",
            "okunmamış:evet",
        ] {
            Query::parse(input).unwrap_or_else(|e| panic!("{input} {e}"));
        }
    }
}
