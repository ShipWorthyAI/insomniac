use std::ffi::OsString;
use std::path::PathBuf;

use insomniac_core::config::{self, Config, ConfigError};

fn config_file_path_from_home(home: Option<OsString>) -> Result<PathBuf, ConfigError> {
    let home = home.ok_or(ConfigError::Io)?;
    Ok(PathBuf::from(home).join("Library/Application Support/insomniac/config.json"))
}

pub fn config_file_path() -> Result<PathBuf, ConfigError> {
    config_file_path_from_home(std::env::var_os("HOME"))
}

pub fn load() -> Config {
    let path = match config_file_path() {
        Ok(path) => path,
        Err(err) => {
            log::warn!("Failed to resolve config path: {}", err.name());
            return config::defaults();
        }
    };
    config::load_config_from_path(&path).unwrap_or_else(|err| {
        log::warn!(
            "Failed to load config from {}: {}",
            path.display(),
            err.name()
        );
        config::defaults()
    })
}

pub fn save(cfg: Config) -> Result<(), ConfigError> {
    let path = config_file_path()?;
    config::save_config_to_path(&path, cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_file_path_errors_when_home_is_missing() {
        assert_eq!(config_file_path_from_home(None), Err(ConfigError::Io));
    }
}
