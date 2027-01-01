//! The sidebar's preferences that only the desktop app has, kept in `sidebar.json` in the
//! data folder (the mailboxes it hides are in the shared settings, `sidebar_hidden`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarPrefs {
    /// Place the frequent destinations together and search above the message list.
    pub quick_folders: bool,
    /// Use the evergreen backdrop independently of the mail and reader theme.
    pub forest_sidebar: bool,
    pub background: usize,
    pub custom: bool,
    pub sort: ListSort,
    pub reversed: bool,
    /// A section with hidden mailboxes ends with a row saying how many ("4 hidden"), to
    /// show them for now. Off, they come back from Settings › Appearance › Sidebar, or a
    /// right-click on the row while it is there.
    pub hidden_row: bool,
    /// The Space switcher at the bottom of the sidebar while there are no
    /// Spaces: Home (every account) and +, to make one. With Spaces it always
    /// shows. Off, the sidebar is as it was before Spaces; back on from Settings › Spaces.
    pub show_space_switcher: bool,
    /// The titles of the sections scrolled out of view wait at the top and bottom of the
    /// sidebar, to go to their section (`sidebar_docks`). Off, they scroll away.
    pub titles_in_view: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListSort {
    #[default]
    Date,
    Sender,
    Subject,
    Attachments,
}

impl Default for SidebarPrefs {
    fn default() -> Self {
        SidebarPrefs {
            quick_folders: cfg!(target_os = "windows"),
            forest_sidebar: cfg!(target_os = "windows"),
            background: 0,
            custom: false,
            sort: ListSort::Date,
            reversed: false,
            hidden_row: true,
            show_space_switcher: !cfg!(target_os = "windows"),
            titles_in_view: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Background {
    pub path: &'static str,
    pub base: u32,
    pub ink: u32,
    pub selected: u32,
}

pub const BACKGROUNDS: [Background; 15] = [
    Background {
        path: "icons/pine-hills.svg",
        base: 0x082622,
        ink: 0x000e13,
        selected: 0x28645a,
    },
    Background {
        path: "icons/blue-alps.svg",
        base: 0x174477,
        ink: 0x04152e,
        selected: 0x2867a8,
    },
    Background {
        path: "icons/tide.svg",
        base: 0x115464,
        ink: 0x011f37,
        selected: 0x177488,
    },
    Background {
        path: "icons/night-city.svg",
        base: 0x30375b,
        ink: 0x050923,
        selected: 0x535891,
    },
    Background {
        path: "icons/starry.svg",
        base: 0x261d4f,
        ink: 0x9573f9,
        selected: 0x604995,
    },
    Background {
        path: "icons/dunes.svg",
        base: 0x78432a,
        ink: 0x260f17,
        selected: 0x945036,
    },
    Background {
        path: "icons/prism.svg",
        base: 0x4c2b63,
        ink: 0x12092c,
        selected: 0x784890,
    },
    Background {
        path: "icons/petals.svg",
        base: 0x64213f,
        ink: 0x240e26,
        selected: 0x963963,
    },
    Background {
        path: "icons/arcs.svg",
        base: 0x153959,
        ink: 0x74beea,
        selected: 0x245880,
    },
    Background {
        path: "icons/bamboo.svg",
        base: 0x384c31,
        ink: 0x091e15,
        selected: 0x526d3f,
    },
    Background {
        path: "icons/graphite.svg",
        base: 0x383e47,
        ink: 0x0b0f15,
        selected: 0x505e70,
    },
    Background {
        path: "icons/bubbles.svg",
        base: 0x214768,
        ink: 0x031d3c,
        selected: 0x306796,
    },
    Background {
        path: "icons/canyon.svg",
        base: 0x68322c,
        ink: 0x210e1b,
        selected: 0x9b4640,
    },
    Background {
        path: "icons/orbit.svg",
        base: 0x272b3b,
        ink: 0x829ce8,
        selected: 0x495974,
    },
    Background {
        path: "icons/summit.svg",
        base: 0x0c4646,
        ink: 0x021d24,
        selected: 0x126665,
    },
];

impl SidebarPrefs {
    pub fn design(self) -> Background {
        BACKGROUNDS
            .get(self.background)
            .copied()
            .unwrap_or(BACKGROUNDS[0])
    }
}

fn custom_path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("sidebar-background.png")
}

pub fn remove_image() -> bool {
    custom_path().is_some_and(|p| match std::fs::remove_file(p) {
        Ok(()) => true,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    })
}

pub fn custom_image() -> Option<std::sync::Arc<gpui::Image>> {
    if !crate::window_frame::kept() {
        return None;
    }
    let path = custom_path()?;
    if std::fs::metadata(&path).ok()?.len() > 5 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let (w, h) =
        image::ImageReader::with_format(std::io::Cursor::new(&bytes), image::ImageFormat::Png)
            .into_dimensions()
            .ok()?;
    (w <= 720 && h <= 1600).then(|| crate::ui::png(&bytes))
}

// A bounded, non-animated local copy. Re-encoding discards location metadata.
// Neither the user's path nor the original photo enters settings or mail.
fn normalize(bytes: &[u8]) -> Option<Vec<u8>> {
    use image::{ImageDecoder, ImageFormat, ImageReader};
    let mut reader = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    if !matches!(
        reader.format()?,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif
    ) {
        return None;
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    limits.max_alloc = Some(160 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let (w, h) = decoder.dimensions();
    if w == 0
        || h == 0
        || w as u64 * h as u64 > 32_000_000
        || decoder.total_bytes() > 144 * 1024 * 1024
    {
        return None;
    }
    let orientation = decoder.orientation().ok();
    let mut image = image::DynamicImage::from_decoder(decoder).ok()?;
    if let Some(o) = orientation {
        image.apply_orientation(o);
    }
    let mut png = std::io::Cursor::new(Vec::new());
    image
        .thumbnail(720, 1600)
        .to_rgba8()
        .write_to(&mut png, ImageFormat::Png)
        .ok()?;
    Some(png.into_inner())
}

pub fn import_image(path: std::path::PathBuf) -> Result<Vec<u8>, &'static str> {
    use std::io::Read;
    let mut bytes = Vec::new();
    let error = "settings-signature-picture-unreadable";
    let file = std::fs::File::open(&path).map_err(|_| error)?;
    if !file.metadata().map_err(|_| error)?.is_file() {
        return Err(error);
    }
    file.take(10 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| error)?;
    if bytes.len() > 10 * 1024 * 1024 {
        return Err("settings-signature-picture-too-large");
    }
    let png = normalize(&bytes).ok_or("settings-signature-picture-not-picture")?;
    let error = "settings-signature-picture-not-saved";
    crate::folders::write_whole(&custom_path().ok_or(error)?, &png).map_err(|_| error)?;
    Ok(png)
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("sidebar.json")
}

/// The saved preferences; the defaults where none are saved (or the file isn't understood).
pub fn load() -> SidebarPrefs {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> SidebarPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// The preferences to save: the last change wins, whichever save finishes last.
static SAVING: crate::folders::Latest<SidebarPrefs> = crate::folders::Latest::new();

/// Saves them off the main thread, written whole or not at all.
pub fn save(prefs: SidebarPrefs) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    SAVING.set(prefs);
    std::thread::spawn(move || {
        if SAVING.write(&path, serde_json::to_vec).is_err() {
            eprintln!("maille: could not save the sidebar's preferences");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_background_presets_and_local_images_are_bounded() {
        assert_eq!(BACKGROUNDS.len(), 15);
        for (index, bg) in BACKGROUNDS.iter().enumerate() {
            let prefs = SidebarPrefs {
                background: index,
                ..Default::default()
            };
            assert_eq!(
                parse(&serde_json::to_vec(&prefs).unwrap()).design().path,
                bg.path
            );
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("assets")
                    .join(bg.path)
                    .is_file()
            );
        }
        assert_eq!(
            parse(br#"{"background":700}"#).design().path,
            BACKGROUNDS[0].path
        );
        assert!(normalize(b"bad image").is_none());
        let bytes = normalize(include_bytes!("../assets/app-icon-56.png")).unwrap();
        let image = image::load_from_memory(&bytes).unwrap();
        assert!(image.width() <= 720 && image.height() <= 1600);
    }

    #[test]
    fn the_hidden_row_shows_unless_turned_off() {
        assert!(SidebarPrefs::default().hidden_row);
        assert!(parse(b"{}").hidden_row);
        assert!(!parse(br#"{"hidden_row":false}"#).hidden_row);
        assert!(parse(b"not json").hidden_row);
    }

    #[test]
    fn the_titles_stay_in_view_unless_turned_off() {
        assert!(SidebarPrefs::default().titles_in_view);
        // Saved before there was the setting: on.
        assert!(parse(br#"{"hidden_row":false}"#).titles_in_view);
        assert!(!parse(br#"{"titles_in_view":false}"#).titles_in_view);
    }

    #[test]
    fn older_settings_pick_up_the_layout_without_overwriting_explicit_choices() {
        let saved = parse(br#"{"show_space_switcher":true,"hidden_row":false}"#);
        assert!(saved.show_space_switcher);
        assert!(!saved.hidden_row);
        assert_eq!(saved.quick_folders, cfg!(target_os = "windows"));
        let disabled = parse(br#"{"quick_folders":false,"forest_sidebar":false}"#);
        assert!(!disabled.quick_folders && !disabled.forest_sidebar);
        assert_eq!(parse(&serde_json::to_vec(&disabled).unwrap()), disabled);
    }

    #[test]
    fn the_space_switcher_respects_its_default_and_saved_value() {
        assert_eq!(
            parse(b"{}").show_space_switcher,
            !cfg!(target_os = "windows")
        );
        assert!(!parse(br#"{"show_space_switcher":false}"#).show_space_switcher);
    }
}
