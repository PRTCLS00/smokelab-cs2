//! Locating the CS2 install to drop the GSI config file. Read-only except for
//! writing SmokeLab's own `gamestate_integration_smokelab.cfg`.
use std::path::{Path, PathBuf};

pub const CFG_FILE: &str = "gamestate_integration_smokelab.cfg";
const CS2_REL: &str = "steamapps/common/Counter-Strike Global Offensive/game/csgo/cfg";

/// Extract library paths from Steam's `libraryfolders.vdf`.
pub fn parse_library_folders(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('"').collect();
            // Expected: ["\t\t", "path", "\t\t", "C:\\Program Files (x86)\\Steam", ""]
            if parts.len() >= 4 && parts[1] == "path" {
                Some(PathBuf::from(parts[3].replace("\\\\", "\\")))
            } else {
                None
            }
        })
        .collect()
}

pub fn candidate_cfg_dirs(steam_root: Option<PathBuf>) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = vec![];
    if let Some(r) = steam_root {
        roots.push(r);
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    roots.push(PathBuf::from(r"C:\Program Files\Steam"));
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(Path::new(&home).join(".steam/steam"));
        roots.push(Path::new(&home).join(".local/share/Steam"));
    }
    let mut libs: Vec<PathBuf> = vec![];
    for r in &roots {
        libs.push(r.clone());
        if let Ok(text) = std::fs::read_to_string(r.join("steamapps/libraryfolders.vdf")) {
            libs.extend(parse_library_folders(&text));
        }
    }
    let mut out: Vec<PathBuf> = vec![];
    for l in libs {
        let p = l.join(CS2_REL);
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Find the CS2 cfg folder on this machine.
pub fn detect_cfg_dir() -> Option<PathBuf> {
    candidate_cfg_dirs(steam_root_from_registry()).into_iter().find(|p| p.is_dir())
}

#[cfg(windows)]
fn steam_root_from_registry() -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let key: Vec<u16> = "Software\\Valve\\Steam\0".encode_utf16().collect();
    let val: Vec<u16> = "SteamPath\0".encode_utf16().collect();
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), val.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut _, &mut size)
    };
    if rc != 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

#[cfg(not(windows))]
fn steam_root_from_registry() -> Option<PathBuf> {
    None
}

pub fn write_cfg(dir: &Path, contents: &str) -> std::io::Result<PathBuf> {
    if !dir.is_dir() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, format!("folder not found: {}", dir.display())));
    }
    let p = dir.join(CFG_FILE);
    std::fs::write(&p, contents)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_library_folders() {
        let vdf = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
	}
}"#;
        let libs = parse_library_folders(vdf);
        assert_eq!(libs, vec![PathBuf::from(r"C:\Program Files (x86)\Steam"), PathBuf::from(r"D:\SteamLibrary")]);
    }

    #[test]
    fn writes_cfg_only_into_existing_folder() {
        let d = tempfile::tempdir().unwrap();
        let p = write_cfg(d.path(), "x").unwrap();
        assert!(p.ends_with(CFG_FILE));
        assert!(write_cfg(&d.path().join("missing"), "x").is_err());
    }
}
