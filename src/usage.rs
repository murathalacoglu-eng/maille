//! Local platform information for the log and diagnostics.
#[cfg(target_os = "macos")]
pub const OS: &str = "macos";
#[cfg(target_os = "windows")]
pub const OS: &str = "windows";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const OS: &str = "linux";

/// The system as people name it, for reports: "macOS", "Windows".
pub fn system_name() -> &'static str {
    match OS {
        "macos" => "macOS",
        "windows" => "Windows",
        _ => "Linux",
    }
}

/// The system's version (`read_system_version`), read once a run: it does not change
/// while the app runs, and Settings › Diagnostics asks for it as it draws.
pub fn system_version() -> String {
    static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    VERSION.get_or_init(read_system_version).clone()
}

/// The system's major version ("26" on a Mac, "11" or "10" on Windows), or empty when it
/// cannot be read.
#[cfg(target_os = "macos")]
fn read_system_version() -> String {
    let mut text = [0u8; 32];
    let mut size = text.len();
    // SAFETY: a NUL-terminated name, and a buffer with its size.
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.osproductversion".as_ptr(),
            text.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if read != 0 {
        return String::new();
    }
    std::ffi::CStr::from_bytes_until_nul(&text)
        .ok()
        .and_then(|version| version.to_str().ok())
        .and_then(|version| version.split('.').next())
        .unwrap_or_default()
        .to_string()
}

/// Windows 11 still calls itself 10.0; its builds start at 22000.
#[cfg(target_os = "windows")]
fn read_system_version() -> String {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::w;

    let mut text = [0u16; 32];
    let mut size = std::mem::size_of_val(&text) as u32;
    // SAFETY: the buffer and its size in bytes are passed together.
    let read = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if read.is_err() {
        return String::new();
    }
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    windows_major(&String::from_utf16_lossy(&text[..end]))
}

/// The distribution and its version ("ubuntu 26.04", "fedora 43"), from os-release.
#[cfg(target_os = "linux")]
fn read_system_version() -> String {
    ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .map(|text| distribution(&text))
        .unwrap_or_default()
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn read_system_version() -> String {
    String::new()
}

/// "ubuntu 26.04" from an os-release file: its `ID` and `VERSION_ID`, kept short and plain.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn distribution(os_release: &str) -> String {
    let field = |name: &str| {
        os_release
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
            .map(|value| {
                value
                    .trim()
                    .trim_matches(['"', '\''])
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
                    .take(24)
                    .collect::<String>()
                    .to_ascii_lowercase()
            })
            .unwrap_or_default()
    };
    let (id, version) = (field("ID"), field("VERSION_ID"));
    match (id.is_empty(), version.is_empty()) {
        (true, _) => String::new(),
        (false, true) => id,
        (false, false) => format!("{id} {version}"),
    }
}

/// "11" or "10" from a Windows build number.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn windows_major(build: &str) -> String {
    match build.trim().parse::<u32>() {
        Ok(build) if build >= 22000 => "11".into(),
        Ok(_) => "10".into(),
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kernel's version of the system is the one the Mac gives people.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_macs_version_is_the_one_sw_vers_says() {
        let out = std::process::Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            read_system_version(),
            said.trim().split('.').next().unwrap()
        );
    }

    #[test]
    fn a_linux_system_is_its_distribution_and_version() {
        let ubuntu = "NAME=\"Ubuntu\"\nVERSION_ID=\"26.04\"\nID=ubuntu\nID_LIKE=debian\n";
        assert_eq!(distribution(ubuntu), "ubuntu 26.04");
        assert_eq!(distribution("ID=arch\nBUILD_ID=rolling\n"), "arch");
        assert_eq!(distribution("ID='Fedora'\nVERSION_ID=43\n"), "fedora 43");
        assert_eq!(distribution("ID=\"x y<z>\"\n"), "xyz");
        assert_eq!(distribution(""), "");
    }

    #[test]
    fn windows_11_is_told_from_10_by_its_build() {
        assert_eq!(windows_major("26100"), "11");
        assert_eq!(windows_major("22000"), "11");
        assert_eq!(windows_major("19045"), "10");
        assert_eq!(windows_major("?"), "");
    }
}
