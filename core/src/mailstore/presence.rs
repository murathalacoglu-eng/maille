//! Snapshot of populated sidebar destinations. Never touch SQLite from paint.
//! One mask per thread. Relabelling invalidates just that row, including on undo.
use super::*;

#[derive(Clone, Copy, Debug, Default)]
pub struct Presence(u16);
impl Presence {
    const VIEWS: [View; 6] = [
        View::Starred,
        View::Done,
        View::Important,
        View::Spam,
        View::Trash,
        View::Priority,
    ];
    fn of(row: &Summary, archive: Option<&str>) -> Self {
        let mut flags = 0;
        for (i, view) in Self::VIEWS.iter().enumerate() {
            if view.takes_on(row, None, archive) {
                flags |= 1 << i;
            }
        }
        if row.unread && row.labels.iter().all(|s| s != "TRASH" && s != "SPAM") {
            flags |= 1 << 6;
            if row.starred {
                flags |= 1 << 7;
            }
        }
        Self(flags)
    }
    pub fn has(self, view: View) -> bool {
        Self::VIEWS
            .iter()
            .position(|&v| v == view.base())
            .is_none_or(|bit| self.0 & (1 << bit) != 0)
    }
    pub fn unread(self) -> bool {
        self.0 & (1 << 6) != 0
    }
    pub fn flagged_unread(self) -> bool {
        self.0 & (1 << 7) != 0
    }
    pub fn include(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

pub(super) fn install(db: &Connection) -> Result<()> {
    let tx = db.unchecked_transaction()?;
    let fresh = !db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='sidebar_presence')",
        [],
        |r| r.get::<_, bool>(0),
    )?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS sidebar_presence(thread INTEGER PRIMARY KEY REFERENCES threads(rowid) ON DELETE CASCADE,mask INTEGER);
        CREATE INDEX IF NOT EXISTS sidebar_mask ON sidebar_presence(mask);
        CREATE TRIGGER IF NOT EXISTS sidebar_new AFTER INSERT ON threads BEGIN
        INSERT OR IGNORE INTO sidebar_presence(thread) VALUES(NEW.rowid); END;
        CREATE TRIGGER IF NOT EXISTS sidebar_change AFTER UPDATE OF labels,message_labels,unread,starred ON threads
        WHEN NEW.labels<>OLD.labels OR NEW.message_labels<>OLD.message_labels OR NEW.unread<>OLD.unread OR NEW.starred<>OLD.starred
        BEGIN UPDATE sidebar_presence SET mask=NULL WHERE thread=NEW.rowid; END;")?;
    if fresh {
        db.execute_batch(
            "INSERT OR IGNORE INTO sidebar_presence(thread) SELECT rowid FROM threads",
        )?;
    }
    tx.commit()?;
    Ok(())
}
impl MailStore {
    pub fn sidebar_presence(&self) -> Option<Presence> {
        locked(&self.sidebar_snapshot).1
    }
    // Make the destination available immediately, before the background writer
    // has committed the move. Its next snapshot reconciles failures and undo.
    pub(super) fn hint_destination(&self, add: &[String], remove: &[String]) {
        let mut snapshot = locked(&self.sidebar_snapshot);
        snapshot.0 = snapshot.0.wrapping_add(1);
        let Some(mask) = snapshot.1.as_mut() else {
            return;
        };
        let has = |s: &str| add.iter().any(|v| v == s);
        for (i, view) in Presence::VIEWS.iter().enumerate() {
            let present = match view {
                View::Trash => has("TRASH"),
                View::Spam => has("SPAM"),
                View::Starred => has("STARRED"),
                View::Important => has("IMPORTANT"),
                View::Done => remove.iter().any(|v| v == "INBOX") && !has("TRASH") && !has("SPAM"),
                _ => false,
            };
            if present {
                mask.0 |= 1 << i;
            }
        }
        if has("UNREAD") {
            mask.0 |= 1 << 6;
        }
    }
    pub(super) fn refresh_presence(&self) -> Result<bool> {
        let revision = locked(&self.sidebar_snapshot).0;
        let pending = self.read(|db| {
            Ok(db.query_row(
                "SELECT EXISTS(SELECT 1 FROM sidebar_presence WHERE mask IS NULL)",
                [],
                |r| r.get::<_, bool>(0),
            )?)
        })?;
        if pending {
            self.write(|tx|{
                let archive=done_label(tx)?;
                let rows=tx.prepare_cached(&format!("SELECT {COLUMNS} FROM threads t {NO_CONTENTS}
                    WHERE t.rowid IN (SELECT thread FROM sidebar_presence WHERE mask IS NULL LIMIT 256)"))?
                    .query_map([],read_stored)?.collect::<rusqlite::Result<Vec<_>>>()?;
                let mut put=tx.prepare_cached("UPDATE sidebar_presence SET mask=?2 WHERE thread=?1")?;
                for row in rows {
                    put.execute(params![row.rowid,Presence::of(&row.summary,archive.as_deref()).0])?;
                }
                Ok(())
            })?;
        }
        {
            let (mask, more) = self.read(|db| {
                let mut mask = Presence::default();
                // Walk distinct values through the covering index, not all messages.
                let mut last = 0u16;
                let mut next =
                    db.prepare_cached("SELECT min(mask) FROM sidebar_presence WHERE mask>?1")?;
                while let Some(n) = next.query_row([last], |r| r.get::<_, Option<u16>>(0))? {
                    mask.0 |= n;
                    last = n;
                }
                let more = db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sidebar_presence WHERE mask IS NULL)",
                    [],
                    |r| r.get::<_, bool>(0),
                )?;
                Ok((mask, more))
            })?;
            if !more {
                let mut snapshot = locked(&self.sidebar_snapshot);
                if snapshot.0 != revision {
                    return Ok(true);
                }
                snapshot.1 = Some(mask);
            }
            return Ok(more);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fake;
    #[test]
    fn read_mail_keeps_the_destination_visible_and_undo_removes_it() {
        let db = MailStore::temp();
        let fake = Fake::new("test@example.org");
        fake.add(Fake::thread("a", &["INBOX", "STARRED", "UNREAD"], now_ms()));
        page(&*fake, &db, View::Inbox, None, None, 10).unwrap();
        db.refresh_presence().unwrap();
        let p = db.sidebar_presence().unwrap();
        assert!(p.has(View::Starred) && p.unread() && p.flagged_unread());
        assert!(!p.has(View::Trash));
        db.relabel_soon(
            "a",
            vec!["TRASH".into()],
            vec!["INBOX".into(), "UNREAD".into()],
        );
        assert!(db.sidebar_presence().unwrap().has(View::Trash));
        assert!(db.flush(std::time::Instant::now() + std::time::Duration::from_secs(5)));
        db.refresh_presence().unwrap();
        let p = db.sidebar_presence().unwrap();
        assert!(p.has(View::Trash) && !p.has(View::Starred) && !p.unread());
        db.relabel("a", &["INBOX"], &["TRASH"]).unwrap();
        db.refresh_presence().unwrap();
        let p = db.sidebar_presence().unwrap();
        assert!(p.has(View::Starred) && !p.has(View::Trash) && !p.unread());
        db.forget_thread("a").unwrap();
        db.refresh_presence().unwrap();
        assert!(!db.sidebar_presence().unwrap().has(View::Starred));
    }
}
