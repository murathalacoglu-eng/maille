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
        DROP TRIGGER IF EXISTS original_removed;
        CREATE INDEX IF NOT EXISTS eml_legacy ON originals(name) WHERE length(name)=32;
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

/// Keep durable originals outside the disposable account store. Folder aliases
/// are a UI convenience only; a changed address must never relocate the data.
pub fn archive_dir(store: &Path) -> PathBuf {
    if let (Some(parent), Some(id)) = (store.parent(), store.file_name().and_then(|s| s.to_str()))
        && (id == "store" || id.starts_with("store-"))
    {
        return parent.join("Arsiv").join(id);
    }
    store.join("Arsiv")
}

pub(super) fn root(db: &Path) -> PathBuf {
    if let Some(mail) = db.parent()
        && mail.ends_with("mail")
        && let Some(store) = mail.parent()
    {
        return archive_dir(store);
    }
    db.with_file_name("Arsiv")
}

fn file(path: &Path, name: &str) -> Option<PathBuf> {
    if !name.bytes().all(|v| v.is_ascii_hexdigit()) {
        return None;
    }
    if name.len() == 32 {
        return Some(
            path.with_file_name("originals")
                .join(&name[..2])
                .join(format!("{name}.eml")),
        );
    }
    if name.len() != 78 || !name[..14].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let month = if name.starts_with("0000") {
        "Tarihsiz".to_string()
    } else {
        format!("{}-{}", &name[..4], &name[4..6])
    };
    Some(root(path).join(month).join(format!(
        "{}-{}-{}_{}-{}-{}_{}.eml",
        &name[..4],
        &name[4..6],
        &name[6..8],
        &name[8..10],
        &name[10..12],
        &name[12..14],
        &name[14..]
    )))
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
fn source(raw: &[u8], name: &str, html: Option<&str>) -> Option<Vec<u8>> {
    if name.starts_with('y') {
        return None;
    }
    let html = html?;
    if html.len() < 4096 || raw.len() > 4 * 1024 * 1024 || raw.len() > html.len().saturating_mul(4)
    {
        return None;
    }
    let parsed = crate::mime::archive_html(raw)?;
    (parsed == html).then(|| format!("e{name}").into_bytes())
}

pub(super) fn is_source(key: &str) -> bool {
    matches!(key.len(), 79 | 97)
        && key.starts_with('e')
        && key.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn load_html(path: &Path, key: &str) -> Option<Vec<u8>> {
    if !is_source(key) {
        return None;
    }
    let path = file(path, &key[1..if key.len() == 79 { 79 } else { 33 }])?;
    let mut bytes = Vec::new();
    use std::io::Read as _;
    std::fs::File::open(path)
        .ok()?
        .take(4 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if hex_digest(&Sha256::digest(&bytes)) != key[key.len() - 64..] {
        return None;
    }
    Some(crate::mime::archive_html(&bytes)?.into_bytes())
}

// Date and hash come from the wire, never the time of download. This also
// makes two labels of the same message converge on one physical file.
#[cfg(test)]
fn publish(db: &Path, raw: &[u8], digest: &[u8], fallback: impl FnOnce() -> i64) -> Result<String> {
    publish_at(db, raw, digest, None, fallback)
}
pub(super) fn publish_at(
    db: &Path,
    raw: &[u8],
    digest: &[u8],
    annual: Option<&String>,
    fallback: impl FnOnce() -> i64,
) -> Result<String> {
    // Preserve the sender's calendar month, including midnight in a non-UTC zone.
    let parsed =
        mail_parser::MessageParser::default().parse_headers(&raw[..raw.len().min(128 * 1024)]);
    let stamp = parsed
        .as_ref()
        .and_then(|m| m.date())
        .filter(|d| d.is_valid() && d.year <= 9999)
        .map(|d| {
            format!(
                "{:04}{:02}{:02}{:02}{:02}{:02}",
                d.year, d.month, d.day, d.hour, d.minute, d.second
            )
        })
        .or_else(|| {
            let fallback_ms = fallback();
            chrono::DateTime::from_timestamp_millis(fallback_ms)
                .filter(|_| fallback_ms != 0)
                .map(|d| d.format("%Y%m%d%H%M%S").to_string())
                .filter(|s| s.len() == 14 && s.bytes().all(|b| b.is_ascii_digit()))
        })
        .unwrap_or_else(|| "00000000000000".into());
    let name = format!("{stamp}{}", hex_digest(digest));
    if let Some(own) = annual {
        return super::annual::save_wire(&root(db), own, &name, raw);
    }
    let path = file(db, &name).context("invalid archive name")?;
    if path.try_exists()? {
        let mut input = std::fs::File::open(&path)?;
        let mut check = Sha256::new();
        if input.metadata()?.len() == raw.len() as u64 {
            use std::io::Read as _;
            let mut buf = [0u8; 16384];
            loop {
                let n = input.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                check.update(&buf[..n]);
            }
            if check.finalize().as_slice() == digest {
                return Ok(name);
            }
        }
        drop(input);
        std::fs::rename(
            &path,
            path.with_extension(format!("{}.damaged", mail::random_hex(8)?)),
        )?;
    }
    restrict_archive(db)?;
    Ok(publish_file(name, path, raw)?.0)
}

fn restrict_archive(db: &Path) -> Result<()> {
    let dir = root(db);
    if !dir.is_dir() {
        std::fs::create_dir_all(&dir)?;
        restrict(&dir, 0o700);
    }
    Ok(())
}

pub(super) fn publish_file(name: String, path: PathBuf, raw: &[u8]) -> Result<(String, PathBuf)> {
    let folder = path.parent().context("missing archive folder")?;
    std::fs::create_dir_all(folder)?;
    restrict(folder, 0o700);
    let temp = path.with_extension(format!("{}.tmp", mail::random_hex(8)?));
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

/// Published files survive index rollbacks and remote deletion. Only the
/// transient file is owned by the writer, never the content-addressed EML.
pub(super) struct Prepared {
    key: String,
    name: String,
    digest: Vec<u8>,
    extra: String,
    pub(super) html_source: Option<Vec<u8>>,
}

impl Prepared {
    pub(super) fn new(
        db: &MailStore,
        key: String,
        date_ms: i64,
        bytes: &[u8],
        html: Option<&str>,
    ) -> Result<Self> {
        let digest = Sha256::digest(bytes).to_vec();
        let extra = crate::mime::attachment_text(bytes);
        let name = publish_at(&db.path, bytes, &digest, db.annual.get(), || date_ms)?;
        Ok(Self {
            html_source: source(bytes, &name, html),
            key,
            name,
            digest,
            extra,
        })
    }
}

pub(super) fn date(content: &Content, key: &str) -> i64 {
    headers(content)
        .find(|h| h.key == key)
        .map_or(0, |h| h.date_ms)
}

pub(super) fn headers(content: &Content) -> impl Iterator<Item = &crate::listing::Header> {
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
    /// Migrate a bounded batch without holding SQLite locks during file I/O.
    /// Both names remain readable until commit. Never unlink an unverified file.
    pub(super) fn migrate_originals(&self, cursor: &mut String) -> Result<bool> {
        let batch = self.read(|db| {
            let mut q = db.prepare_cached(
                "SELECT thread,message,name,digest FROM originals
                WHERE length(name)=32 AND name>?1 ORDER BY name LIMIT 12",
            )?;
            Ok(q.query_map([cursor.as_str()], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Vec<u8>>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?)
        })?;
        let more = batch.len() == 12;
        let mut ready = Vec::new();
        for (thread, message, old, digest) in batch {
            *cursor = old.clone();
            let Some(path) = file(&self.path, &old) else {
                continue;
            };
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if Sha256::digest(&bytes).as_slice() != digest.as_slice() {
                continue;
            }
            let name = publish_at(&self.path, &bytes, &digest, None, || {
                self.read(|db| {
                    Ok(db.query_row(
                        "SELECT data FROM loaded_contents WHERE thread=?1",
                        [thread],
                        |row| row.get::<_, Vec<u8>>(0),
                    )?)
                })
                .ok()
                .and_then(|data| serde_json::from_slice::<Content>(&data).ok())
                .map_or(0, |content| date(&content, &message))
            })?;
            ready.push((thread, message, old, digest, name, path));
        }
        if !ready.is_empty() {
            let obsolete=self.write(move|tx|{
                let mut done=Vec::new();
                for (thread,message,old,digest,name,path) in ready {
                    if tx.execute("UPDATE originals SET name=?1 WHERE thread=?2 AND message=?3 AND name=?4 AND digest=?5",
                        params![name,thread,message,old,digest])?!=0 {
                        let src=format!("e{old}{}",hex_digest(&digest));
                        tx.execute("UPDATE contents SET html=?1 WHERE thread=?2 AND html=?3",
                            params![format!("e{name}").as_bytes(),thread,src.as_bytes()])?;
                        done.push(path);
                    }
                }
                Ok(done)
            })?;
            for path in obsolete {
                let _ = std::fs::remove_file(path);
            }
        }
        Ok(more)
    }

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
        let result = if name.starts_with('y') {
            super::annual::wire(&root(&self.path), &name)
                .map_err(|_| std::io::Error::from(std::io::ErrorKind::NotFound))
        } else {
            std::fs::read(file(&self.path, &name)?)
        };
        match result {
            Ok(bytes) if Sha256::digest(&bytes).as_slice() == digest.as_slice() => {
                return Some(bytes);
            }
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => return None,
            _ => (),
        };
        self.write_soon(move |tx| {
            if tx.execute(
                "DELETE FROM contents WHERE thread=?1 AND typeof(html)='blob'
                AND substr(CAST(html AS TEXT),1,1+length(?2))='e'||?2",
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
        let protected: Vec<_> = self
            .years()
            .into_iter()
            .filter(|y| y.protected)
            .map(|y| y.year)
            .collect();
        let limit = self.attachment_limit();
        let missing = || {
            content
                .iter()
                .flat_map(headers)
                .filter(|h| !saved.contains(&h.key))
        };
        let Some(key) = missing()
            .find(|h| {
                required(h) <= limit
                    || chrono::DateTime::from_timestamp_millis(h.date_ms)
                        .is_some_and(|d| protected.contains(&chrono::Datelike::year(&d)))
            })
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
        let date_ms = content.as_ref().map_or(0, |c| date(c, &key));
        let name = publish_at(&self.path, &raw, &digest, self.annual.get(), || date_ms)?;
        let projected = source(&raw, &name, html.as_deref());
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_month_is_the_messages_own_and_files_are_idempotent() {
        let db = MailStore::temp();
        let raw = b"Date: Sun, 1 Feb 2026 00:01:02 +0300\r\nSubject: ../bad\r\n\r\nbody";
        let digest = Sha256::digest(raw);
        let name = publish(db.path(), raw, &digest, || 0).unwrap();
        let path = file(db.path(), &name).unwrap();
        assert!(path.parent().unwrap().ends_with("2026-02"));
        assert!(
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("2026-02-01_00-01-02_")
        );
        assert_eq!(publish(db.path(), raw, &digest, || 1).unwrap(), name);
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
        assert_eq!(std::fs::read(&path).unwrap(), raw);
        assert!(file(db.path(), "../../test").is_none());
        assert_eq!(
            root(Path::new("data/store-123/mail/mail.db")),
            Path::new("data/Arsiv/store-123")
        );
        db.close();
        std::fs::remove_dir_all(db.path().parent().unwrap()).unwrap();
    }
}
