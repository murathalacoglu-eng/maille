//! Whether a thread matches what a search asks beside its words. Its row says most of it;
//! who each message is to takes its messages, half a megabyte for a long conversation. So
//! those are gone through once, for what a search asks of them, which is kept beside them
//! (`met`): the same search again, or another, today or after a restart, reads only that.

use super::What;
use super::{COLUMNS, Content, NO_CONTENTS, Query, Result, locked, mail, read_row};
use crate::listing::{Earlier, Header};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;

/// The table of what searches read of the messages kept, a row a thread, gone with the
/// thread and with its messages (`forget`). Not a schema change: a version that does not
/// know it opens the database, and what it keeps meanwhile is told by `state`.
pub(super) fn keep_met(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS met (
           thread INTEGER PRIMARY KEY REFERENCES threads (rowid) ON DELETE CASCADE,
           state INTEGER NOT NULL,
           people TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS recipient_terms (
           thread INTEGER PRIMARY KEY REFERENCES contents(thread) ON DELETE CASCADE,
           sent_to TEXT NOT NULL,
           copied TEXT NOT NULL
         );
         CREATE TRIGGER IF NOT EXISTS recipient_changed AFTER UPDATE OF data ON contents BEGIN
           DELETE FROM recipient_terms WHERE thread=OLD.thread;
           DELETE FROM met WHERE thread=OLD.thread;
         END;
         CREATE TRIGGER IF NOT EXISTS recipient_deleted AFTER DELETE ON contents BEGIN
           DELETE FROM met WHERE thread=OLD.thread;
         END;",
    )?;
    Ok(())
}

/// A negative filter only. The full matcher remains authoritative for
/// draft status, current labels and names. Never duplicate bodies or Bcc.
fn put_terms<'a>(
    tx: &Transaction<'_>,
    id: i64,
    headers: impl Iterator<Item = &'a Header>,
) -> Result<()> {
    let mut to = std::collections::BTreeSet::new();
    let mut cc = std::collections::BTreeSet::new();
    let mut bytes = 0;
    for header in headers {
        for (people, pool) in [(&header.to, &mut to), (&header.cc, &mut cc)] {
            for person in people {
                for word in [&person.address, &person.name] {
                    if !word.is_empty() && pool.insert(word.as_str()) {
                        bytes += word.len() + 1;
                        // Huge distribution lists use the ordinary search path.
                        if bytes > 16 * 1024 {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
    let join = |terms: std::collections::BTreeSet<&str>| {
        let mut out = String::new();
        for term in terms {
            out.push_str(&term.to_lowercase());
            out.push('\n');
        }
        out
    };
    tx.prepare_cached(
        "INSERT OR REPLACE INTO recipient_terms(thread,sent_to,copied) VALUES (?1,?2,?3)",
    )?
    .execute(params![id, join(to), join(cc)])?;
    Ok(())
}

pub(super) fn index_recipients(tx: &Transaction<'_>, id: i64, content: &Content) -> Result<()> {
    put_terms(
        tx,
        id,
        std::iter::once(&content.header).chain(content.earlier.iter().map(|m| &m.header)),
    )
}

/// Read old messages in bounded idle transactions. A missing entry, including
/// an unreadable old record, always falls back to the ordinary matcher.
pub(super) fn backfill(db: &mut Connection) -> Result<bool> {
    const KEY: &str = "recipient_terms_v1";
    let tx = db.transaction()?;
    let from = super::get_value::<i64>(&tx, KEY)?.unwrap_or(i64::MAX);
    if from == i64::MIN {
        return Ok(false);
    }
    let start = std::time::Instant::now();
    let mut end = i64::MIN;
    {
        let mut scan=tx.prepare_cached(
            "SELECT c.thread,c.bytes,r.thread FROM contents c LEFT JOIN recipient_terms r ON r.thread=c.thread
             WHERE c.thread<?1 ORDER BY c.thread DESC LIMIT 64")?;
        let mut read = tx.prepare_cached("SELECT data FROM loaded_contents WHERE thread=?1")?;
        let mut rows = scan.query([from])?;
        let mut bytes = 0;
        while let Some(row) = rows.next()? {
            let id = row.get::<_, i64>(0)?;
            let size = row.get::<_, i64>(1)?;
            if row.get::<_, Option<i64>>(2)?.is_none() && size <= 8 * 1024 * 1024 {
                let kept = read.query_row([id], |r| {
                    let data = r.get_ref(0)?.as_blob()?;
                    bytes += data.len();
                    Ok(serde_json::from_slice::<Headers>(data).ok())
                })?;
                if let Some(headers) = kept {
                    put_terms(
                        &tx,
                        id,
                        std::iter::once(&headers.header)
                            .chain(headers.earlier.iter().map(|e| &e.header)),
                    )?;
                }
            }
            end = id;
            if bytes >= 2 * 1024 * 1024 || start.elapsed() >= std::time::Duration::from_millis(20) {
                break;
            }
        }
    }
    super::set_value(&tx, KEY, &end)?;
    tx.commit()?;
    Ok(end != i64::MIN)
}

// Only all-positive recipient groups are mandatory. An OR with a sender,
// subject or negative term must still get the full evaluation.
struct Recipients(Vec<Vec<(usize, String)>>);
impl Recipients {
    fn new(query: &Query) -> Self {
        Self(
            query
                .groups
                .iter()
                .filter(|g| !g.0.is_empty())
                .filter_map(|g| {
                    g.0.iter()
                        .map(|term| match &term.what {
                            What::To(s) if !term.not => Some((0, s.to_lowercase())),
                            What::Cc(s) if !term.not => Some((1, s.to_lowercase())),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()
                })
                .collect(),
        )
    }
    fn excludes(&self, db: &Connection, id: i64) -> Result<bool> {
        if self.0.is_empty() {
            return Ok(false);
        }
        let reject = db
            .prepare_cached("SELECT sent_to,copied FROM recipient_terms WHERE thread=?1")?
            .query_row([id], |row| {
                let fields = [row.get_ref(0)?.as_str()?, row.get_ref(1)?.as_str()?];
                Ok(self.0.iter().any(|group| {
                    !group
                        .iter()
                        .any(|(field, needle)| fields[*field].contains(needle))
                }))
            })
            .optional()?;
        Ok(reject.unwrap_or(false))
    }
}

/// The thread's messages are kept anew: what was read of them before is of no use.
pub(super) fn forget(tx: &Transaction, rowid: i64) -> Result<()> {
    tx.prepare_cached("DELETE FROM met WHERE thread = ?1")?
        .execute([rowid])?;
    Ok(())
}

/// What a search read of the messages of threads, to be kept.
#[derive(Default)]
pub(super) struct Learned(Vec<(i64, i64, String)>);

impl Learned {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Only of threads still there. One whose messages changed since is told by its state.
    pub(super) fn keep(&self, tx: &Transaction) -> Result<()> {
        let mut put = tx.prepare_cached(
            "INSERT OR REPLACE INTO met (thread, state, people)
             SELECT rowid, ?2, ?3 FROM threads WHERE rowid = ?1",
        )?;
        for (rowid, state, people) in &self.0 {
            put.execute(params![rowid, state, people])?;
        }
        Ok(())
    }
}

/// For a query settled by standard flags alone, avoid decoding a full
/// conversation summary. Per-message labels can override the thread flags
/// (Row::counted), so defer those rows to the regular matcher. No input
/// strings are copied to SQL. Mixed ORs and custom labels also fall through.
fn flag_query(query: &Query) -> Option<String> {
    use crate::query::{Flag, Place};
    if query.is_empty() {
        return None;
    }
    let mut conditions = Vec::new();
    for group in &query.groups {
        let [term] = group.0.as_slice() else {
            return None;
        };
        let condition = match &term.what {
            What::Is(Flag::Read) => "unread = 0".to_owned(),
            What::Is(Flag::Unread) => "unread <> 0".to_owned(),
            What::Is(Flag::Starred) => "starred <> 0".to_owned(),
            What::In(Place::Anywhere) => "1".to_owned(),
            What::In(place) => {
                let name = match place {
                    Place::Inbox => "INBOX",
                    Place::Sent => "SENT",
                    Place::Drafts => "DRAFT",
                    Place::Trash => "TRASH",
                    Place::Spam => "SPAM",
                    _ => return None,
                };
                format!("EXISTS (SELECT 1 FROM json_each(labels) WHERE value='{name}')")
            }
            _ => return None,
        };
        conditions.push(if term.not {
            format!("NOT ({condition})")
        } else {
            condition
        });
    }
    Some(format!(
        "SELECT CASE WHEN message_labels='[]' THEN ({}) END FROM threads WHERE rowid=?1",
        conditions.join(" AND ")
    ))
}

/// What a search asks beside its words, of one thread after the other.
pub(super) struct Asked<'a, L> {
    rest: &'a Query,
    today: chrono::NaiveDate,
    label: L,
    learned: Mutex<Learned>,
    recipients: Recipients,
    flags: Option<String>,
}

impl<'a, L: Fn(&str) -> Option<String>> Asked<'a, L> {
    pub(super) fn new(rest: &'a Query, label: L) -> Self {
        Asked {
            rest,
            today: crate::query::today(),
            label,
            learned: Default::default(),
            recipients: Recipients::new(rest),
            flags: flag_query(rest),
        }
    }

    /// What it read of messages, to keep for the next search.
    pub(super) fn learned(&self) -> Learned {
        std::mem::take(&mut locked(&self.learned))
    }

    /// Whether the thread surely matches. Told by its row alone where that says it (its
    /// flags, its date, its labels), else with who its messages are from and to.
    pub(super) fn matches(&self, db: &Connection, rowid: i64) -> Result<bool> {
        if let Some(sql) = &self.flags
            && let Some(answer) = db
                .prepare_cached(sql)?
                .query_row([rowid], |r| r.get::<_, Option<bool>>(0))?
        {
            return Ok(answer);
        }
        if self.recipients.excludes(db, rowid)? {
            return Ok(false);
        }
        let (_, mut row) = db
            .prepare_cached(&format!(
                "SELECT {COLUMNS} FROM threads t {NO_CONTENTS} WHERE t.rowid = ?1"
            ))?
            .query_row([rowid], |row| read_row(row, false, None))?;
        let text = crate::query::haystack(&row);
        if let Some(matches) = self.rest.matches(&row, &text, self.today, &self.label) {
            return Ok(matches);
        }
        // Asked on their own: the lengths are in the record's head, so the messages are not
        // read for them.
        let lengths = db
            .prepare_cached(
                "SELECT snippet, message_count, length(data), octet_length(html)
                 FROM contents WHERE thread = ?1",
            )?
            .query_row([rowid], |kept| {
                Ok((
                    kept.get::<_, String>(0)?,
                    kept.get::<_, i64>(1)?,
                    kept.get::<_, i64>(2)?,
                    kept.get::<_, Option<i64>>(3)?,
                ))
            })
            .optional()?;
        // Not kept, or not as it is now: only its row is known.
        let Some(lengths) = lengths.filter(|kept| {
            kept.0 == row.snippet && usize::try_from(kept.1) == Ok(row.message_count)
        }) else {
            return Ok(false);
        };
        let state = {
            let mut state = DefaultHasher::new();
            (&row.id, &row.message_ids, row.timestamp_ms, &lengths).hash(&mut state);
            state.finish().cast_signed()
        };
        let known = db
            .prepare_cached("SELECT people FROM met WHERE thread = ?1 AND state = ?2")?
            .query_row([rowid, state], |met| met.get::<_, String>(0))
            .optional()?
            .and_then(|people| serde_json::from_str::<Met>(&people).ok());
        let met = match known {
            Some(met) => met,
            None => {
                let kept = db
                    .prepare_cached("SELECT c.data FROM loaded_contents c WHERE thread = ?1")?
                    .query_row([rowid], |kept| {
                        Ok(serde_json::from_slice::<Headers>(
                            kept.get_ref(0)?.as_blob()?,
                        ))
                    })?;
                let Ok(met) = kept.map(Met::from) else {
                    return Ok(false);
                };
                let people = serde_json::to_string(&met)?;
                locked(&self.learned).0.push((rowid, state, people));
                met
            }
        };
        let content = Content::from(met);
        if !content.filed_as(&row.message_labels) {
            return Ok(false);
        }
        content.fill(&mut row);
        let text = crate::query::haystack(&row);
        Ok(self.rest.matches(&row, &text, self.today, &self.label) == Some(true))
    }
}

/// `Content` without what its messages say, which is passed over as it is read.
#[derive(Deserialize)]
struct Headers {
    participants: String,
    earlier: Vec<Headed>,
    #[serde(default)]
    aside: Vec<Headed>,
    #[serde(default)]
    listed_in: Option<mail::Bin>,
    header: Header,
}

#[derive(Deserialize)]
struct Headed {
    #[serde(default)]
    header: Header,
}

/// What a search asks of a thread's messages, as `met` keeps it.
#[derive(Serialize, Deserialize)]
struct Met {
    participants: String,
    latest: Who,
    earlier: Vec<Who>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    aside: Vec<Who>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    listed_in: Option<mail::Bin>,
}

/// The same of one message.
#[derive(Serialize, Deserialize)]
struct Who {
    from: mail::Person,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    to: Vec<mail::Person>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cc: Vec<mail::Person>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bcc: Vec<mail::Person>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    files: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    draft: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bin: Option<mail::Bin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
}

impl From<Header> for Who {
    fn from(header: Header) -> Self {
        Who {
            from: header.from,
            to: header.to,
            cc: header.cc,
            bcc: header.bcc,
            files: header.attachments.into_iter().map(|a| a.name).collect(),
            draft: header.draft,
            bin: header.bin,
            subject: header.protected_subject,
        }
    }
}

impl From<Who> for Header {
    fn from(who: Who) -> Self {
        let file = |name| mail::Attachment {
            message_id: String::new(),
            attachment_id: String::new(),
            name,
            mime: String::new(),
            size: 0,
            rfc_message_id: None,
        };
        Header {
            from: who.from,
            to: who.to,
            cc: who.cc,
            bcc: who.bcc,
            attachments: who.files.into_iter().map(file).collect(),
            draft: who.draft,
            bin: who.bin,
            protected_subject: who.subject,
            ..Default::default()
        }
    }
}

impl From<Headers> for Met {
    fn from(kept: Headers) -> Self {
        let each = |messages: Vec<Headed>| messages.into_iter().map(|m| m.header.into()).collect();
        Met {
            participants: kept.participants,
            latest: kept.header.into(),
            earlier: each(kept.earlier),
            aside: each(kept.aside),
            listed_in: kept.listed_in,
        }
    }
}

impl From<Met> for Content {
    fn from(met: Met) -> Self {
        let each = |messages: Vec<Who>| {
            (messages.into_iter())
                .map(|who| Earlier {
                    header: who.into(),
                    ..Default::default()
                })
                .collect()
        };
        Content {
            participants: met.participants,
            header: met.latest.into(),
            earlier: each(met.earlier),
            aside: each(met.aside),
            listed_in: met.listed_in,
            ..Default::default()
        }
    }
}
