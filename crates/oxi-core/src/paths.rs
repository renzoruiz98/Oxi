use std::ffi::OsString;
use std::path::PathBuf;

use crate::{Error, Result};

/// Environment variable that overrides where Oxi keeps its data.
pub const DATA_DIR_ENV: &str = "OXI_DATA_DIR";

/// Directory for persistent data such as logs and sessions.
pub fn data_dir() -> Result<PathBuf> {
    resolve_data_dir(std::env::var_os(DATA_DIR_ENV), dirs::data_dir())
}

/// Directory where log files are written.
pub fn log_dir() -> Result<PathBuf> {
    Ok(data_dir()?.join("logs"))
}

// Split out from `data_dir` so the precedence rules can be tested without touching the environment
fn resolve_data_dir(
    override_dir: Option<OsString>,
    platform_dir: Option<PathBuf>,
) -> Result<PathBuf> {
    match override_dir {
        // An empty value is treated as unset, as shells often leave it around that way
        Some(dir) if !dir.is_empty() => Ok(PathBuf::from(dir)),
        _ => platform_dir
            .map(|dir| dir.join("oxi"))
            .ok_or(Error::NoDataDir),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_wins_over_the_platform_directory() {
        let dir = resolve_data_dir(Some("/custom".into()), Some("/home/u/.local/share".into()));
        assert_eq!(dir.unwrap(), PathBuf::from("/custom"));
    }

    #[test]
    fn platform_directory_gets_an_oxi_subfolder() {
        let dir = resolve_data_dir(None, Some("/home/u/.local/share".into()));
        assert_eq!(dir.unwrap(), PathBuf::from("/home/u/.local/share/oxi"));
    }

    #[test]
    fn empty_override_is_ignored() {
        let dir = resolve_data_dir(Some("".into()), Some("/base".into()));
        assert_eq!(dir.unwrap(), PathBuf::from("/base/oxi"));
    }

    #[test]
    fn fails_when_no_directory_is_known() {
        assert!(matches!(
            resolve_data_dir(None, None),
            Err(Error::NoDataDir)
        ));
    }
}
