//! Exact RFC 5322 archive for the desktop. Never use a subject, provider key or file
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
        CREATE TABLE IF NOT EXISTS downloaded_parts (
          message TEXT NOT NULL, attachment TEXT NOT NULL,
          thread INTEGER NOT NULL REFERENCES contents(thread) ON DELETE CASCADE,
          name TEXT NOT NULL, digest BLOB NOT NULL,
          PRIMARY KEY(message,attachment)
        ) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS downloaded_thread ON downloaded_parts(thread);
        CREATE TRIGGER IF NOT EXISTS downloaded_removed AFTER DELETE ON downloaded_parts BEGIN
          INSERT OR IGNORE INTO discarded_parts VALUES(OLD.name,unixepoch());
        END;
        CREATE TABLE IF NOT EXISTS eml_deferred (
          thread INTEGER PRIMARY KEY REFERENCES contents(thread) ON DELETE CASCADE,
          needed INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS originals (
          thread INTEGER NOT NULL REFERENCES contents(thread) ON DELETE CASCADE,
          message TEXT NOT NULL, name TEXT NOT NULL, digest BLOB NOT NULL, extra TEXT NOT NULL,
          PRIMARY KEY (thread,message)
        ) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS eml_message ON originals(message);
        CREATE TRIGGER IF NOT EXISTS downloaded_archived AFTER INSERT ON originals BEGIN
          DELETE FROM downloaded_parts WHERE message=NEW.message;
        END;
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

fn hex_digest(digest: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Prefer the EML as the HTML source when it renders identically. Never
/// parse a huge attachment on each open just to recover a small HTML part.
fn source(raw: &[u8], name: &str, html: Option<&str>, digest: &[u8]) -> Option<Vec<u8>> {
    let html = html?;
    if html.len() < 4096 || raw.len() > 4 * 1024 * 1024 || raw.len() > html.len().saturating_mul(4)
    {
        return None;
    }
    let parsed = crate::mime::archive_html(raw)?;
    (parsed == html).then(|| format!("e{name}{}", hex_digest(digest)).into_bytes())
}

pub(super) fn is_source(key: &str) -> bool {
    key.len() == 97 && key.starts_with('e') && key.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn load_html(path: &Path, key: &str) -> Option<Vec<u8>> {
    if !is_source(key) {
        return None;
    }
    let path = file(path, &key[1..33])?;
    let mut bytes = Vec::new();
    use std::io::Read as _;
    std::fs::File::open(path)
        .ok()?
        .take(4 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if hex_digest(&Sha256::digest(&bytes)) != key[33..] {
        return None;
    }
    Some(crate::mime::archive_html(&bytes)?.into_bytes())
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
    publish_file(name, path, raw)
}

fn publish_file(name: String, path: PathBuf, raw: &[u8]) -> Result<(String, PathBuf)> {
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

/// Uncommitted files are dropped with their batch, including when the row
/// changed or the writer rolled back. Only link bytes from an exact wire fetch.
pub(super) struct Prepared {
    key: String,
    name: String,
    path: PathBuf,
    digest: Vec<u8>,
    extra: String,
    pub(super) html_source: Option<Vec<u8>>,
    linked: Cell<bool>,
    committed: Cell<bool>,
}

impl Prepared {
    pub(super) fn new(
        db: &MailStore,
        key: String,
        bytes: &[u8],
        html: Option<&str>,
    ) -> Result<Self> {
        let digest = Sha256::digest(bytes).to_vec();
        let extra = crate::mime::attachment_text(bytes);
        let (name, path) = publish(&db.path, bytes)?;
        Ok(Self {
            html_source: source(bytes, &name, html, &digest),
            key,
            name,
            path,
            digest,
            extra,
            linked: Cell::new(false),
            committed: Cell::new(false),
        })
    }

    pub(super) fn finish(&self, success: bool) {
        self.committed.set(success && self.linked.get());
        self.linked.set(false);
    }
}

impl Drop for Prepared {
    fn drop(&mut self) {
        if !self.committed.get() {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

fn headers(content: &Content) -> impl Iterator<Item = &crate::listing::Header> {
    std::iter::once(&content.header)
        .chain(content.earlier.iter().map(|m| &m.header))
        .chain(content.aside.iter().map(|m| &m.header))
        .filter(|h| !h.key.is_empty() && !h.draft)
}

fn required(h: &crate::listing::Header) -> u64 {
    h.attachments
        .iter()
        .map(|f| f.size.max(1))
        .max()
        .unwrap_or(0)
}

pub(super) fn eligible(content: &Content, limit: u64) -> impl Iterator<Item = String> + '_ {
    headers(content)
        .filter(move |h| required(h) <= limit)
        .map(|h| h.key.clone())
}

fn keys(content: &Content) -> Vec<String> {
    let mut keys: Vec<_> = eligible(content, u64::MAX).collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

pub(super) fn link_batch(
    tx: &Transaction,
    thread: i64,
    content: &Content,
    ready: &[Prepared],
) -> Result<()> {
    if ready.is_empty() {
        return Ok(());
    }
    let mut extra = false;
    for item in ready {
        if item.html_source.is_some() {
            tx.execute(
                "DELETE FROM originals WHERE thread=?1 AND message=?2",
                params![thread, item.key],
            )?;
        }
        let linked = tx.execute(
            "INSERT OR IGNORE INTO originals(thread,message,name,digest,extra)
            VALUES (?1,?2,?3,?4,?5)",
            params![thread, item.key, item.name, item.digest, item.extra],
        )? != 0;
        item.linked.set(linked);
        extra |= linked && !item.extra.is_empty();
    }
    let saved: i64 = tx.query_row(
        "SELECT count(*) FROM originals WHERE thread=?1",
        [thread],
        |r| r.get(0),
    )?;
    if saved == ready.len() as i64 && ready.len() == keys(content).len() {
        tx.execute("DELETE FROM eml_work WHERE thread=?1", [thread])?;
    }
    if extra {
        index(tx, thread)?;
    }
    Ok(())
}

#[cfg(windows)]
pub(super) fn room(path: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let Some(folder) = path.parent() else {
        return true;
    };
    let path: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0u64;
    // SAFETY: terminated UTF-16 path and one valid writable output.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    ok == 0 || available > 2 * 1024 * 1024 * 1024
}
#[cfg(not(windows))]
pub(super) fn room(_: &Path) -> bool {
    true
}

impl MailStore {
    pub fn set_attachment_limit(&self, bytes: u64) {
        self.attachment_limit.store(bytes, Ordering::SeqCst);
        self.write_soon(move |tx| {
            let limit = bytes.min(i64::MAX as u64) as i64;
            tx.execute("INSERT OR IGNORE INTO eml_work(thread) SELECT thread FROM eml_deferred WHERE needed<=?1", [limit])?;
            tx.execute("DELETE FROM eml_deferred WHERE needed<=?1", [limit])?;
            Ok(())
        });
    }

    pub(crate) fn active_attachment_limit(&self) -> Option<u64> {
        self.originals
            .load(Ordering::SeqCst)
            .then(|| self.attachment_limit())
    }

    pub(crate) fn attachment_limit(&self) -> u64 {
        self.attachment_limit.load(Ordering::SeqCst)
    }

    /// Desktop accounts always archive mail. The flag only selects list layout.
    pub fn start_archive(&self, individual_messages: bool) {
        self.archive_messages
            .store(individual_messages, Ordering::SeqCst);
        self.originals.store(true, Ordering::SeqCst);
        self.write_soon(move |tx| {
            if tx.execute("INSERT OR IGNORE INTO eml_mode VALUES (1)", [])? != 0 {
                tx.execute(
                    "INSERT OR IGNORE INTO eml_work(thread) SELECT thread FROM contents",
                    [],
                )?;
            }
            Ok(())
        });
    }

    pub(super) fn archive_batch(
        &self,
        client: &mail::Client,
        ids: &[String],
    ) -> (Vec<Result<Vec<mail::Message>>>, mail::Originals) {
        let mut raw = mail::Originals::new();
        let messages = if self.originals.load(Ordering::SeqCst) {
            client.archive_threads(ids, Some(&mut raw))
        } else {
            client.threads(ids)
        };
        (messages, raw)
    }

    pub(super) fn pending_originals(&self) -> Result<u64> {
        if !self.originals.load(Ordering::SeqCst) {
            return Ok(0);
        }
        self.read(|db| {
            Ok(db.query_row("SELECT count(*) FROM eml_work", [], |r| r.get::<_, i64>(0))? as u64)
        })
    }

    pub(crate) fn archived_attachment(&self, key: &str, id: &str, raw: &[u8]) -> Option<Vec<u8>> {
        if crate::mime::is_part_index(id) {
            return None;
        }
        let (name, mime, size) = self
            .read(|db| {
                Ok(db.query_row(
                    "SELECT f.name,f.mime,f.size FROM originals o JOIN files f ON f.thread=o.thread
             WHERE o.message=?1 AND f.message=?1 AND f.attachment=?2 LIMIT 1",
                    params![key, id],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, i64>(2)?,
                        ))
                    },
                )?)
            })
            .ok()?;
        crate::mime::exact_attachment(raw, &name, &mime, size.try_into().ok()?)
    }

    /// Only a complete, verified part may be used offline. Never manufacture an
    /// EML out of a partial response, or let provider IDs become file names.
    pub(crate) fn downloaded_part(&self, key: &str, id: &str) -> Option<Vec<u8>> {
        self.active_attachment_limit()?;
        let (name, digest) = self
            .read(|db| {
                Ok(db.query_row(
                    "SELECT name,digest FROM downloaded_parts WHERE message=?1 AND attachment=?2",
                    params![key, id],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)),
                )?)
            })
            .ok()?;
        if name.len() != 32 || !name.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let path = parts::root(&self.path)
            .join(&name[..2])
            .join(format!("{name}.bin"));
        if let Ok(bytes) = std::fs::read(path)
            && Sha256::digest(&bytes).as_slice() == digest.as_slice()
        {
            return Some(bytes);
        }
        let _ = self.write(move |tx| {
            tx.execute("DELETE FROM downloaded_parts WHERE name=?1", [name])?;
            Ok(())
        });
        None
    }

    pub(crate) fn remember_part(&self, key: &str, id: &str, bytes: &[u8]) -> Result<()> {
        if self.active_attachment_limit().is_none() || bytes.is_empty() || !room(&self.path) {
            return Ok(());
        }
        let thread = self.read(|db| {
            Ok(db
                .query_row(
                    "SELECT f.thread FROM files f JOIN contents c ON c.thread=f.thread
             WHERE f.message=?1 AND f.attachment=?2 LIMIT 1",
                    params![key, id],
                    |r| r.get::<_, i64>(0),
                )
                .optional()?)
        })?;
        let Some(thread) = thread else { return Ok(()) };
        let name = mail::random_hex(16)?;
        let path = parts::root(&self.path)
            .join(&name[..2])
            .join(format!("{name}.bin"));
        let (name, path) = publish_file(name, path, bytes)?;
        let digest = Sha256::digest(bytes).to_vec();
        let (key, id) = (key.to_owned(), id.to_owned());
        let result = self.write(move |tx| Ok(tx.execute(
            "INSERT OR IGNORE INTO downloaded_parts(message,attachment,thread,name,digest)
             SELECT ?1,?2,?3,?4,?5 WHERE EXISTS(SELECT 1 FROM files WHERE thread=?3 AND message=?1 AND attachment=?2)
             AND NOT EXISTS(SELECT 1 FROM originals WHERE message=?1)",
             params![key,id,thread,name,digest])?));
        if !matches!(result, Ok(1)) {
            let _ = std::fs::remove_file(path);
        }
        result.map(|_| ())
    }

    pub(crate) fn original(&self, key: &str) -> Option<Vec<u8>> {
        if key.is_empty() || !self.originals.load(Ordering::SeqCst) {
            return None;
        }
        let (thread, name, digest) = self
            .read(|db| {
                Ok(db.query_row(
                    "SELECT thread,name,digest FROM originals WHERE message=?1 LIMIT 1",
                    [key],
                    |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, Vec<u8>>(2)?,
                        ))
                    },
                )?)
            })
            .ok()?;
        match std::fs::read(file(&self.path, &name)?) {
            Ok(bytes) if Sha256::digest(&bytes).as_slice() == digest.as_slice() => {
                return Some(bytes);
            }
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => return None,
            _ => (),
        };
        self.write_soon(move |tx| {
            if tx.execute(
                "DELETE FROM contents WHERE thread=?1 AND typeof(html)='blob'
                AND substr(CAST(html AS TEXT),1,33)='e'||?2",
                params![thread, name],
            )? != 0
            {
                index(tx, thread)?;
            } else if tx.execute(
                "DELETE FROM originals WHERE thread=?1 AND name=?2",
                params![thread, name],
            )? != 0
            {
                tx.execute(
                    "INSERT OR IGNORE INTO eml_work(thread) VALUES(?1)",
                    [thread],
                )?;
                index(tx, thread)?;
            }
            Ok(())
        });
        None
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
        let content = (!mail::is_message_row(&id))
            .then(|| serde_json::from_slice::<Content>(&data).ok())
            .flatten();
        let keys = content.as_ref().map(keys).unwrap_or_default();
        let saved = self.read(|db| {
            let mut stmt = db.prepare_cached("SELECT message FROM originals WHERE thread=?1")?;
            Ok(stmt
                .query_map([thread], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<std::collections::HashSet<_>>>()?)
        })?;
        let limit = self.attachment_limit();
        let missing = || {
            content
                .iter()
                .flat_map(headers)
                .filter(|h| !saved.contains(&h.key))
        };
        let Some(key) = missing()
            .find(|h| required(h) <= limit)
            .map(|h| h.key.clone())
        else {
            // A message may contain both a tiny document and a large video.
            // Keep the eligible documents even when we cannot keep the full EML.
            for h in missing() {
                for f in h.attachments.iter().filter(|f| f.size.max(1) <= limit) {
                    if self.downloaded_part(&h.key, &f.attachment_id).is_some() {
                        continue;
                    }
                    crate::quota::go_on()?;
                    match client.download(&h.key, &f.attachment_id) {
                        Err(e) if super::backfill::waits(&e) => return Err(e),
                        _ => {}
                    }
                }
            }
            let deferred = missing()
                .map(required)
                .min()
                .map(|n| n.min(i64::MAX as u64) as i64);
            self.write(move |tx| {
                if tx.execute("DELETE FROM eml_work WHERE seq=?1", [seq])? != 0 {
                    tx.execute("DELETE FROM eml_deferred WHERE thread=?1", [thread])?;
                    if let Some(size) = deferred {
                        tx.execute(
                            "INSERT INTO eml_deferred(thread,needed) VALUES(?1,?2)",
                            params![thread, size],
                        )?;
                    }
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
            Err(err) if super::backfill::waits(&err) => return Err(err),
            _ => {
                self.write(move |tx| {
                    tx.execute(
                        "UPDATE eml_work SET retry=unixepoch()+3600 WHERE seq=?1",
                        [seq],
                    )?;
                    Ok(())
                })?;
                // A single bad message must not stall the rest of an account.
                return Ok(true);
            }
        };
        if !self.originals.load(Ordering::SeqCst) {
            return Ok(false);
        }
        crate::quota::go_on()?;
        let last = keys.len() == saved.len() + 1 && saved.iter().all(|key| keys.contains(key));
        let extra = crate::mime::attachment_text(&raw);
        let digest = Sha256::digest(&raw).to_vec();
        let can_render =
            raw.len() <= 4 * 1024 * 1024 && content.as_ref().is_some_and(|c| c.header.key == key);
        let html: Option<String> = if can_render {
            self.read(|db| {
                Ok(db
                    .query_row(
                        "SELECT html FROM loaded_contents WHERE thread=?1",
                        [thread],
                        |r| r.get(0),
                    )
                    .optional()?
                    .flatten())
            })?
        } else {
            None
        };
        let (name, path) = publish(&self.path, &raw)?;
        let projected = source(&raw, &name, html.as_deref(), &digest);
        let result = self.write(move |tx| {
            let added = tx.execute(
                "INSERT OR IGNORE INTO originals(thread, message, name, digest, extra)
                 SELECT thread, ?2, ?3, ?4, ?5 FROM eml_work
                 WHERE seq = ?1 AND EXISTS (SELECT 1 FROM eml_mode)",
                params![seq, key, name, digest, extra],
            )?;
            if added != 0
                && let Some(source) = projected
            {
                tx.execute(
                    "UPDATE contents SET html=?1 WHERE thread=?2",
                    params![source, thread],
                )?;
            }
            if added != 0 && last {
                tx.execute("DELETE FROM eml_work WHERE seq=?1", [seq])?;
            }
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
