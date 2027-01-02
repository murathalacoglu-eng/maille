use super::*;

#[derive(Clone, Debug, Default)]
pub struct ArchiveStats {
    pub years: Vec<YearStats>,
    pub deferred: u64,
    pub waiting: u64,
    pub last_success: Option<i64>,
}
#[derive(Clone, Debug, Default)]
pub struct YearStats {
    pub year: i32,
    pub messages: u64,
    pub originals: u64,
    pub first: Option<i64>,
    pub latest: Option<i64>,
    pub pending_index: u64,
    pub bytes: u64,
    pub search_bytes: u64,
}
const SUCCESS: &str = "archive-last-completed-ms";
fn size(dir: &Path) -> u64 {
    if !safe(dir) {
        return 0;
    }
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            let path = e.path();
            if !safe(&path) {
                return 0;
            }
            match e.file_type() {
                Ok(k) if k.is_dir() => size(&path),
                Ok(k) if k.is_file() => e.metadata().map_or(0, |m| m.len()),
                _ => 0,
            }
        })
        .sum()
}
impl MailStore {
    pub(in crate::mailstore) fn completed_archive(&self) -> Result<()> {
        self.write(|tx| set_value(tx, SUCCESS, &now_ms()))
    }
    pub fn annual_path(&self) -> PathBuf {
        originals::root(&self.path)
    }
    /// Called by the storage inspector on a background thread only.
    pub fn archive_stats(&self) -> Result<ArchiveStats> {
        let own = self.annual.get().context("account not set")?;
        let root = self.annual_path();
        let mut report = self.read(|db| {
            Ok(ArchiveStats {
                deferred: db.query_row("SELECT count(*) FROM eml_deferred", [], |r| {
                    r.get::<_, i64>(0)
                })? as u64,
                waiting: db.query_row("SELECT count(*) FROM year_queue", [], |r| {
                    r.get::<_, i64>(0)
                })? as u64,
                last_success: get_value(db, SUCCESS)?,
                ..Default::default()
            })
        })?;
        for year in years(&root) {
            let folder = year_path(&root, year);
            let manifest = identity(&folder, year, own)?;
            let db = connection(&folder, false)?;
            let valid: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM metadata WHERE uuid=?1 AND owner=?2 AND year=?3)",
                params![manifest.uuid, own, year],
                |r| r.get(0),
            )?;
            anyhow::ensure!(valid, "wrong archive");
            let mut stat=db.query_row("SELECT count(*),count(wire),min(stamp),max(stamp),(SELECT count(*) FROM changed) FROM messages",[],|r|Ok(YearStats{
                year,messages:r.get::<_,i64>(0)? as u64,originals:r.get::<_,i64>(1)? as u64,first:r.get(2)?,latest:r.get(3)?,pending_index:r.get::<_,i64>(4)? as u64,..Default::default()
            }))?;
            stat.bytes = size(&folder);
            stat.search_bytes = size(&folder.join("search"));
            report.years.push(stat);
        }
        Ok(report)
    }

    /// Never writes to or imports the archive. Validate both the identity and
    /// actual message bytes, including separately stored MIME bundles.
    pub fn verify_archive(&self) -> Result<ArchiveStats> {
        let report = self.archive_stats()?;
        let root = self.annual_path();
        let known = self.read(|db| {
            Ok(db
                .prepare("SELECT year FROM year_books WHERE protected=1")?
                .query_map([], |r| r.get::<_, i32>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?)
        })?;
        anyhow::ensure!(
            known
                .iter()
                .all(|y| report.years.iter().any(|s| s.year == *y)),
            "missing protected year"
        );
        anyhow::ensure!(!report.years.is_empty(), "empty archive");
        for stat in &report.years {
            let folder = year_path(&root, stat.year);
            let db = connection(&folder, false)?;
            let checked: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
            anyhow::ensure!(checked == "ok", "archive check failed");
            self.validate_copy(&root, &db, stat.year)?;
        }
        Ok(report)
    }
}
