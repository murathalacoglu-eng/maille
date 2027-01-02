//! Large rendered bodies live beside the account database. SQLite's storage class
//! distinguishes a reference from mail supplied by a sender (even binary-looking HTML).
//! Publish an immutable record before committing its pointer. Readers of the previous
//! WAL snapshot can continue to use the old version until the next maintenance pass.
use super::*;
use rusqlite::{
    functions::FunctionFlags,
    types::{Value, ValueRef},
};
use std::io::{Read as _, Write as _};

const LIMIT: usize = 64 * 1024;
const MAX: usize = 128 * 1024 * 1024;

fn valid(key: &str) -> bool {
    key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

fn save(store: &Store, bytes: &[u8]) -> Result<String> {
    let key = mail::random_hex(16)?;
    let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    out.write_all(bytes)?;
    let compressed = out.finish()?;
    store
        .mail_bucket(&key[..2], true)?
        .checkpoint_bytes(&key, &compressed)?;
    Ok(key)
}

fn load(store: &Store, key: &str) -> Option<Vec<u8>> {
    if !valid(key) {
        return None;
    }
    let compressed = store.mail_bucket(&key[..2], false).ok()?.load_bytes(key)?;
    let mut bytes = Vec::new();
    flate2::read::DeflateDecoder::new(compressed.as_slice())
        .take((MAX + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= MAX).then_some(bytes)
}

/// Invalid references noticed on a reader are repaired by the single writer,
/// never by writing through a search connection.
pub(super) type Missing = Arc<Mutex<HashMap<i64, String>>>;
pub(super) fn register(
    db: &Connection,
    store: Option<&Store>,
    path: &Path,
    writer: bool,
    missing: Missing,
) -> Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY;
    let path = path.to_owned();
    let records = store.map(Store::reader);
    db.create_scalar_function("mail_unpack", 2, flags, move |ctx| {
        let value = ctx.get_raw(0);
        let (bytes, html) = match value {
            ValueRef::Text(k) => (k, false),
            ValueRef::Blob(k) => (k, true),
            _ => return Ok(Value::Null),
        };
        let body = std::str::from_utf8(bytes).ok().and_then(|key| {
            if annual::cache_key(key) {
                annual::cached(&path, key)
            } else if html && originals::is_source(key) {
                originals::load_html(&path, key)
            } else {
                load(records.as_ref()?, key)
            }
        });
        if body.is_none()
            && let Ok(name) = std::str::from_utf8(bytes)
            && (valid(name) || annual::cache_key(name) || (html && originals::is_source(name)))
        {
            let mut queue = locked(&missing);
            if queue.len() < 512 {
                queue.insert(ctx.get(1)?, name.to_owned());
            }
        }
        // A lost cache file is a miss, never the raw key in a displayed message.
        Ok(match (body, html) {
            (Some(bytes), false) => Value::Blob(bytes),
            (Some(bytes), true) => String::from_utf8(bytes)
                .map(Value::Text)
                .unwrap_or(Value::Null),
            (None, false) => Value::Blob(Vec::new()),
            (None, true) => Value::Null,
        })
    })?;
    if writer {
        let records = store.map(Store::reader);
        db.create_scalar_function("mail_pack", 1, flags, move |ctx| {
            let value = ctx.get_raw(0);
            let (bytes, html) = match value {
                ValueRef::Text(k) => (k, true),
                ValueRef::Blob(k) => (k, false),
                _ => return Ok(Value::Null),
            };
            if (LIMIT..=MAX).contains(&bytes.len())
                && let Some(store) = &records
                && let Ok(key) = save(store, bytes)
            {
                return Ok(if html {
                    Value::Blob(key.into_bytes())
                } else {
                    Value::Text(key)
                });
            }
            // Inline is always a valid fallback, including a read-only parts folder.
            Ok(if html {
                Value::Text(String::from_utf8_lossy(bytes).into_owned())
            } else {
                Value::Blob(bytes.to_vec())
            })
        })?;
    }
    Ok(())
}

/// A connection-local projection keeps the old query contract. SQLite only
/// resolves a referenced column when the statement actually reads that column.
pub(super) fn view(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TEMP VIEW loaded_contents AS
        SELECT thread,snippet,message_count,bytes,opened_ms,
          CASE WHEN typeof(data)='text' THEN mail_unpack(data,thread) ELSE data END AS data,
          CASE WHEN typeof(html)='blob' THEN mail_unpack(html,thread) ELSE html END AS html
        FROM main.contents;",
    )?;
    Ok(())
}

pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS discarded_parts (name TEXT PRIMARY KEY, since INTEGER NOT NULL);
        CREATE INDEX IF NOT EXISTS discarded_since ON discarded_parts(since);
        CREATE TRIGGER IF NOT EXISTS drop_parts AFTER DELETE ON contents BEGIN
          INSERT OR IGNORE INTO discarded_parts SELECT OLD.data,unixepoch() WHERE typeof(OLD.data)='text';
          INSERT OR IGNORE INTO discarded_parts SELECT CAST(OLD.html AS TEXT),unixepoch() WHERE typeof(OLD.html)='blob';
        END;
        CREATE TRIGGER IF NOT EXISTS change_parts AFTER UPDATE OF data,html ON contents BEGIN
          INSERT OR IGNORE INTO discarded_parts SELECT OLD.data,unixepoch() WHERE typeof(OLD.data)='text' AND OLD.data IS NOT NEW.data;
          INSERT OR IGNORE INTO discarded_parts SELECT CAST(OLD.html AS TEXT),unixepoch() WHERE typeof(OLD.html)='blob' AND OLD.html IS NOT NEW.html;
        END;")?;
    Ok(())
}

pub(super) fn root(path: &Path) -> PathBuf {
    path.with_file_name("parts")
}

pub(super) fn clear(path: &Path) {
    let _ = std::fs::remove_dir_all(root(path));
}

pub(super) fn sweep(db: &mut Connection, path: &Path) -> Result<bool> {
    let tx = db.transaction()?;
    let mut keys =
        tx.prepare("SELECT name FROM discarded_parts WHERE since < unixepoch()-600 LIMIT 256")?;
    let names = keys
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(keys);
    for key in names {
        let result = if annual::cache_key(&key) {
            if annual::release(&tx, path, &key).is_err() {
                continue;
            }
            Ok(())
        } else if valid(&key) {
            std::fs::remove_file(root(path).join(&key[..2]).join(format!("{key}.bin")))
        } else {
            Ok(())
        };
        if let Err(err) = result
            && err.kind() != std::io::ErrorKind::NotFound
        {
            continue;
        }
        tx.execute("DELETE FROM discarded_parts WHERE name=?1", [key])?;
    }
    tx.commit()?;
    Ok(
        db.query_row("SELECT EXISTS(SELECT 1 FROM discarded_parts)", [], |row| {
            row.get(0)
        })?,
    )
}

pub(super) fn repair(db: &mut Connection, missing: &Missing) -> Result<()> {
    let bad = std::mem::take(&mut *locked(missing));
    if bad.is_empty() {
        return Ok(());
    }
    let tx = db.transaction()?;
    for (thread, name) in bad {
        // Never evict a newer version which replaced the missing one.
        if tx.execute(
            "DELETE FROM contents WHERE thread=?1 AND (data=?2 OR html=CAST(?2 AS BLOB))",
            params![thread, name],
        )? != 0
        {
            index(&tx, thread)?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Move existing bodies a few at a time, only when both work lanes are idle.
/// Do not VACUUM a large live archive: freed pages are reused by future writes.
pub(super) fn migrate_batch(db: &mut Connection) -> Result<bool> {
    const CURSOR: &str = "body_parts_cursor";
    let tx = db.transaction()?;
    let from = get_value::<i64>(&tx, CURSOR)?.unwrap_or(i64::MIN);
    if from == i64::MAX {
        return Ok(false);
    }
    let mut scan=tx.prepare("SELECT thread,length(data),octet_length(html) FROM contents WHERE thread>?1 ORDER BY thread LIMIT 256")?;
    let batch = scan
        .query_map([from], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)? as usize,
                r.get::<_, Option<i64>>(2)?.unwrap_or_default() as usize,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(scan);
    let mut end = i64::MAX;
    let mut moved = 0usize;
    for (id, data, html) in batch {
        if data >= LIMIT || html >= LIMIT {
            tx.execute(
                "UPDATE contents SET
                data=CASE WHEN length(data)>=65536 THEN mail_pack(data) ELSE data END,
                html=CASE WHEN octet_length(html)>=65536 THEN mail_pack(html) ELSE html END
                WHERE thread=?1",
                [id],
            )?;
            moved += data + html;
        }
        end = id;
        if moved >= 1024 * 1024 {
            break;
        }
    }
    set_value(&tx, CURSOR, &end)?;
    tx.commit()?;
    Ok(end != i64::MAX)
}
