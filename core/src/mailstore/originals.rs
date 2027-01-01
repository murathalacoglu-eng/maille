//! Optional exact RFC 5322 copies. Never use a subject, provider key or file
//! name from a message as a disk path. Work is secondary to the normal fill.
use super::*;
use sha2::{Digest, Sha256};
use std::io::Write as _;

pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS eml_mode (enabled INTEGER PRIMARY KEY);
        CREATE TABLE IF NOT EXISTS eml_work (
          seq INTEGER PRIMARY KEY AUTOINCREMENT,
          thread INTEGER UNIQUE NOT NULL REFERENCES contents(thread) ON DELETE CASCADE,
          retry INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS eml_next ON eml_work(retry,seq);
        CREATE TABLE IF NOT EXISTS originals (
          thread INTEGER NOT NULL REFERENCES contents(thread) ON DELETE CASCADE,
          message TEXT NOT NULL, name TEXT NOT NULL, digest BLOB NOT NULL, extra TEXT NOT NULL,
          PRIMARY KEY (thread,message)
        ) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS eml_message ON originals(message);
        CREATE TRIGGER IF NOT EXISTS original_removed AFTER DELETE ON originals BEGIN
          INSERT OR IGNORE INTO discarded_parts VALUES(OLD.name || '.eml',unixepoch());
        END;
        CREATE TRIGGER IF NOT EXISTS original_needed AFTER INSERT ON contents
          WHEN EXISTS(SELECT 1 FROM eml_mode) BEGIN
          INSERT INTO eml_work(thread) VALUES(NEW.thread);
        END;
        CREATE TRIGGER IF NOT EXISTS original_updated AFTER UPDATE OF opened_ms ON contents
          WHEN EXISTS(SELECT 1 FROM eml_mode) BEGIN
          DELETE FROM eml_work WHERE thread=NEW.thread;
          INSERT INTO eml_work(thread) VALUES(NEW.thread);
        END;",
    )?;
    Ok(())
}

fn file(path: &Path, name: &str) -> Option<PathBuf> {
    if name.len() != 32 || !name.bytes().all(|v| v.is_ascii_hexdigit()) {
        return None;
    }
    Some(
        path.with_file_name("originals")
            .join(&name[..2])
            .join(format!("{name}.eml")),
    )
}

pub(super) fn discard(path: &Path, key: &str) -> std::io::Result<()> {
    if let Some(f) = file(path, key) {
        std::fs::remove_file(f)?;
    }
    Ok(())
}

fn publish(path: &Path, raw: &[u8]) -> Result<(String, PathBuf)> {
    let name = mail::random_hex(16)?;
    let path = file(path, &name).context("invalid archive name")?;
    let folder = path.parent().context("missing archive folder")?;
    std::fs::create_dir_all(folder)?;
    restrict(folder, 0o700);
    let temp = path.with_extension("tmp");
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    restrict(&temp, 0o600);
    let result = (|| -> std::io::Result<()> {
        out.write_all(raw)?;
        out.sync_all()?;
        drop(out);
        std::fs::rename(&temp, &path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result?;
    Ok((name, path))
}

impl MailStore {
    /// The account setting, off until explicitly selected. Disabling stops all
    /// new transfers. Local copies follow retention and Clear kept mail.
    pub fn enable_originals(&self, on: bool) {
        self.originals.store(on, Ordering::SeqCst);
        self.write_soon(move |tx| {
            if on {
                if tx.execute("INSERT OR IGNORE INTO eml_mode VALUES (1)", [])? != 0 {
                    tx.execute(
                        "INSERT OR IGNORE INTO eml_work(thread) SELECT thread FROM contents",
                        [],
                    )?;
                }
            } else {
                tx.execute_batch("DELETE FROM eml_mode; DELETE FROM eml_work;")?;
            }
            Ok(())
        });
    }

    pub(crate) fn original(&self, key: &str) -> Option<Vec<u8>> {
        if key.is_empty() || !self.originals.load(Ordering::SeqCst) {
            return None;
        }
        let (name, digest) = self
            .read(|db| {
                Ok(db.query_row(
                    "SELECT name,digest FROM originals WHERE message=?1 LIMIT 1",
                    [key],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)),
                )?)
            })
            .ok()?;
        let bytes = std::fs::read(file(&self.path, &name)?).ok()?;
        (Sha256::digest(&bytes).as_slice() == digest.as_slice()).then_some(bytes)
    }

    pub(super) fn fetch_original(&self, client: &mail::Client) -> Result<bool> {
        if !self.originals.load(Ordering::SeqCst) {
            return Ok(false);
        }
        let next = self.read(|db| {
            Ok(db
                .query_row(
                    "SELECT w.seq, w.thread, t.id, c.data
                 FROM eml_work w CROSS JOIN loaded_contents c ON c.thread = w.thread
                 CROSS JOIN threads t ON t.rowid = w.thread
                 WHERE w.retry <= unixepoch() ORDER BY w.retry, w.seq LIMIT 1",
                    [],
                    |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, i64>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, Vec<u8>>(3)?,
                        ))
                    },
                )
                .optional()?)
        })?;
        let Some((seq, thread, id, data)) = next else {
            return Ok(false);
        };
        let mut keys = Vec::new();
        if !mail::is_message_row(&id)
            && let Ok(c) = serde_json::from_slice::<Content>(&data)
        {
            keys = std::iter::once(&c.header)
                .chain(c.earlier.iter().map(|m| &m.header))
                .chain(c.aside.iter().map(|m| &m.header))
                .filter(|h| !h.key.is_empty() && !h.draft && h.bin.is_none())
                .map(|h| h.key.clone())
                .collect();
        }
        let saved = self.read(|db| {
            let mut stmt = db.prepare_cached("SELECT message FROM originals WHERE thread=?1")?;
            Ok(stmt
                .query_map([thread], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<std::collections::HashSet<_>>>()?)
        })?;
        let Some(key) = keys.iter().find(|key| !saved.contains(*key)).cloned() else {
            self.write(move |tx| {
                if tx.execute("DELETE FROM eml_work WHERE seq=?1", [seq])? != 0 {
                    let mut changed = false;
                    for old in saved.iter().filter(|key| !keys.contains(*key)) {
                        tx.execute(
                            "DELETE FROM originals WHERE thread=?1 AND message=?2",
                            params![thread, old],
                        )?;
                        changed = true;
                    }
                    if changed {
                        index(tx, thread)?;
                    }
                }
                Ok(())
            })?;
            return Ok(true);
        };
        crate::quota::go_on()?;
        let raw = match client.download(&key, mail::ORIGINAL) {
            Ok(bytes) if !bytes.is_empty() => bytes,
            Err(err) if err.is::<crate::quota::Held>() => return Err(err),
            failed => {
                self.write(move |tx| {
                    tx.execute(
                        "UPDATE eml_work SET retry=unixepoch()+3600 WHERE seq=?1",
                        [seq],
                    )?;
                    Ok(())
                })?;
                failed?;
                bail!("empty original message")
            }
        };
        if !self.originals.load(Ordering::SeqCst) {
            return Ok(false);
        }
        crate::quota::go_on()?;
        let extra = crate::mime::attachment_text(&raw);
        let digest = Sha256::digest(&raw).to_vec();
        let (name, path) = publish(&self.path, &raw)?;
        let result = self.write(move |tx| {
            let added = tx.execute(
                "INSERT OR IGNORE INTO originals(thread, message, name, digest, extra)
                 SELECT thread, ?2, ?3, ?4, ?5 FROM eml_work
                 WHERE seq = ?1 AND EXISTS (SELECT 1 FROM eml_mode)",
                params![seq, key, name, digest, extra],
            )?;
            if added != 0 && !extra.is_empty() {
                index(tx, thread)?;
            }
            Ok(added != 0)
        });
        if !matches!(result, Ok(true)) {
            let _ = std::fs::remove_file(path);
        }
        result?;
        Ok(true)
    }
}

/// Limit the extra posting list for a single conversation, even with many files.
pub(super) fn append(tx: &Transaction, rowid: i64, text: &mut String) -> Result<()> {
    let mut stmt = tx.prepare_cached(
        "SELECT extra FROM originals WHERE thread=?1 AND extra<>'' ORDER BY message",
    )?;
    let mut rows = stmt.query([rowid])?;
    let start = text.len();
    while let Some(row) = rows.next()? {
        if text.len() - start >= 256 * 1024 {
            break;
        }
        text.push('\n');
        text.push_str(row.get_ref(0)?.as_str()?);
    }
    Ok(())
}
