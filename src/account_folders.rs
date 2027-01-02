//! Human-readable access to each local store. Keep the actual path stable for
//! SQLite, pending sends, existing backups and older versions of Maille.
use crate::settings::AccountRef;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

fn name(email: &str) -> Option<String> {
    let address = email.trim().to_ascii_lowercase();
    if !crate::mail::is_address(&address)
        || address.starts_with('.')
        || address.contains(['/', '\\', '*', '?', ':', '"', '<', '>', '|'])
    {
        return None;
    }
    let stem = address.split('.').next()?.trim_end();
    if matches!(stem, "con" | "prn" | "aux" | "nul")
        || (stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && stem.as_bytes()[3].is_ascii_digit())
    {
        return None;
    }
    Some(address)
}

// Never follow a junction in the directory containing our own links.
fn plain_dir(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    meta.is_dir()
}

#[cfg(windows)]
fn link(target: &Path, alias: &Path) -> std::io::Result<()> {
    junction::create(target, alias)
}
#[cfg(unix)]
fn link(target: &Path, alias: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, alias)
}
#[cfg(not(any(windows, unix)))]
fn link(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

fn same_target(alias: &Path, target: &Path) -> bool {
    let Ok(dest) = fs::read_link(alias) else {
        return false;
    };
    #[cfg(windows)]
    if let Some(plain) = dest.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        return Path::new(plain) == target;
    }
    dest == target
}

// Name collisions or unsupported filesystems: use the verified native location.
// Never replace a directory, even if it looks empty.
fn named(target: &Path, email: &str) -> Option<PathBuf> {
    let alias_name = name(email)?;
    let root = target.parent()?.join("Hesaplar");
    if !root.exists() {
        let _ = fs::create_dir(&root);
    }
    if !plain_dir(&root) {
        return None;
    }
    let alias = root.join(alias_name);
    if fs::symlink_metadata(&alias).is_err() {
        link(target, &alias).ok()?;
    }
    same_target(&alias, target).then_some(alias)
}

fn unlink(target: &Path, email: &str) {
    let (Some(parent), Some(file)) = (target.parent(), name(email)) else {
        return;
    };
    let root = parent.join("Hesaplar");
    let alias = root.join(file);
    if plain_dir(&root) && same_target(&alias, target) {
        // Only the link, even for an account with a very large archive.
        #[cfg(windows)]
        let _ = fs::remove_dir(&alias);
        #[cfg(unix)]
        let _ = fs::remove_file(&alias);
    }
}

pub(super) fn open_path(id: &str, email: &str) -> Option<PathBuf> {
    let target = crate::store::account_dir(id).ok()?;
    if !plain_dir(&target) {
        return None;
    }
    Some(named(&target, email).unwrap_or(target))
}

pub(super) fn archive_path(id: &str, email: &str) -> Option<PathBuf> {
    let store = crate::store::account_dir(id).ok()?;
    if !plain_dir(&store) {
        return None;
    }
    let path = maille_core::mailstore::archive_dir(&store);
    let parent = path.parent()?;
    for dir in [parent, path.as_path()] {
        if !dir.exists() {
            let _ = fs::create_dir(dir);
        }
        if !plain_dir(dir) {
            return None;
        }
    }
    Some(named(&path, email).unwrap_or(path))
}

type Accounts = Vec<(String, String)>;
// Only the account list matters. Avoid touching disk on every settings change.
// One worker serializes updates and skips superseded lists.
static CURRENT: LazyLock<Mutex<Accounts>> = LazyLock::new(Default::default);
static APPLIED: LazyLock<Mutex<Accounts>> = LazyLock::new(Default::default);

pub(super) fn refresh(accounts: &[AccountRef], cx: &mut gpui::App) {
    let mut current = CURRENT.lock().unwrap();
    if current.len() == accounts.len()
        && current
            .iter()
            .zip(accounts)
            .all(|((id, email), a)| a.id == *id && a.email == *email)
    {
        return;
    }
    *current = accounts
        .iter()
        .map(|a| (a.id.clone(), a.email.clone()))
        .collect();
    drop(current);
    cx.background_executor()
        .spawn(async {
            let mut before = APPLIED.lock().unwrap();
            let now = CURRENT.lock().unwrap().clone();
            for pair in before.iter().filter(|pair| !now.contains(pair)) {
                if let Ok(path) = crate::store::account_dir(&pair.0) {
                    unlink(&path, &pair.1);
                }
            }
            for (id, email) in &now {
                if let Ok(path) = crate::store::account_dir(id) {
                    // A newly added account can still be connecting. This makes
                    // a link only; the store creates its own directory on first use.
                    let _ = named(&path, email);
                    let _ = archive_path(id, email);
                }
            }
            *before = now;
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_folders_point_only_to_the_right_account() {
        let root = std::env::temp_dir().join(format!(
            "maille-folders-{}",
            crate::mail::new_account_id().unwrap()
        ));
        fs::create_dir(&root).unwrap();
        let a = root.join("store-a");
        let b = root.join("store-b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        fs::write(a.join("check"), "A").unwrap();
        fs::write(b.join("check"), "B").unwrap();
        let first = named(&a, "Info@Example.com").unwrap();
        let second = named(&b, "sales@example.com").unwrap();
        assert_eq!(first, root.join("Hesaplar/info@example.com"));
        assert_eq!(named(&a, "info@example.com"), Some(first.clone()));
        assert_eq!(fs::read_to_string(first.join("check")).unwrap(), "A");
        assert_eq!(fs::read_to_string(second.join("check")).unwrap(), "B");
        assert!(named(&b, "info@example.com").is_none());
        unlink(&b, "info@example.com");
        assert!(first.is_dir());
        unlink(&a, "info@example.com");
        assert!(fs::symlink_metadata(&first).is_err());
        assert_eq!(fs::read_to_string(a.join("check")).unwrap(), "A");
        fs::create_dir(&first).unwrap();
        assert!(named(&a, "info@example.com").is_none());
        unlink(&a, "info@example.com");
        assert!(first.is_dir());
        fs::remove_dir_all(&b).unwrap();
        unlink(&b, "sales@example.com");
        assert!(fs::symlink_metadata(&second).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn folder_names_are_safe_single_components() {
        assert_eq!(
            name(" Team+Sales@Example.com ").as_deref(),
            Some("team+sales@example.com")
        );
        for bad in [
            "",
            "../other@example.com",
            "C:/mail@example.com",
            "a?@example.com",
            "con.x@example.com",
            "lpt1.test@example.com",
        ] {
            assert!(name(bad).is_none());
        }
    }
}
