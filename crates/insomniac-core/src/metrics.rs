use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;
const MAX_METRICS_JSON_BYTES: usize = 64 * 1024;
const MAX_METRICS_JSON_BYTES_U64: u64 = 64 * 1024;
const TEMP_FILE_CREATE_ATTEMPTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metrics {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub total_blinks: u64,
    #[serde(default)]
    pub session_count: u64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            total_blinks: 0,
            session_count: 0,
        }
    }
}

impl Metrics {
    fn with_default_schema_version(self) -> Self {
        if self.schema_version == 0 {
            return Self {
                schema_version: SCHEMA_VERSION,
                ..self
            };
        }

        self
    }

    pub fn record_blink(&mut self) {
        self.total_blinks = self.total_blinks.saturating_add(1);
    }

    pub fn record_session_start(&mut self) {
        self.session_count = self.session_count.saturating_add(1);
    }

    pub fn average_blinks_per_session(&self) -> f64 {
        if self.session_count == 0 {
            return 0.0;
        }

        self.total_blinks as f64 / self.session_count as f64
    }
}

pub fn metrics_file_path_from_home(home: Option<OsString>) -> std::io::Result<PathBuf> {
    let home =
        home.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "HOME is not set"))?;
    Ok(PathBuf::from(home).join("Library/Application Support/insomniac/metrics.json"))
}

pub fn metrics_file_path() -> std::io::Result<PathBuf> {
    metrics_file_path_from_home(std::env::var_os("HOME"))
}

pub fn load() -> Metrics {
    match metrics_file_path() {
        Ok(path) => load_from_path(&path),
        Err(_) => Metrics::default(),
    }
}

pub fn save(metrics: &Metrics) -> std::io::Result<()> {
    let path = metrics_file_path()?;
    save_to_path(&path, metrics)
}

pub fn record_session_start() -> std::io::Result<Metrics> {
    let path = metrics_file_path()?;
    record_session_start_to_path(&path)
}

pub fn record_blink() -> std::io::Result<Metrics> {
    let path = metrics_file_path()?;
    record_blink_to_path(&path)
}

fn load_from_path(path: &Path) -> Metrics {
    let Ok(file) = File::open(path) else {
        return Metrics::default();
    };

    let Ok(metadata) = file.metadata() else {
        return Metrics::default();
    };

    if metadata.len() > MAX_METRICS_JSON_BYTES_U64 {
        return Metrics::default();
    }

    let mut data = String::new();
    let mut reader = file.take(MAX_METRICS_JSON_BYTES_U64 + 1);
    let Ok(_) = reader.read_to_string(&mut data) else {
        return Metrics::default();
    };

    if data.len() > MAX_METRICS_JSON_BYTES {
        return Metrics::default();
    };

    serde_json::from_str::<Metrics>(&data)
        .map(Metrics::with_default_schema_version)
        .unwrap_or_default()
}

pub fn record_session_start_to_path(path: &Path) -> std::io::Result<Metrics> {
    update_to_path(path, Metrics::record_session_start)
}

pub fn record_blink_to_path(path: &Path) -> std::io::Result<Metrics> {
    update_to_path(path, Metrics::record_blink)
}

fn update_to_path(
    path: &Path,
    update_metrics: impl FnOnce(&mut Metrics),
) -> std::io::Result<Metrics> {
    let mut metrics = load_from_path(path);
    update_metrics(&mut metrics);
    save_to_path(path, &metrics)?;
    Ok(metrics)
}

fn save_to_path(path: &Path, metrics: &Metrics) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let (temp_path, mut file) = create_temp_file(path)?;
    let json = serde_json::to_string_pretty(metrics).map_err(std::io::Error::other)?;

    if let Err(err) = write_metrics_json(&mut file, json.as_bytes()) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(err);
    }

    std::fs::rename(temp_path, path)
}

fn create_temp_file(path: &Path) -> std::io::Result<(PathBuf, File)> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path.file_name().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "metrics path must include a file name",
        )
    })?;

    for _ in 0..TEMP_FILE_CREATE_ATTEMPTS {
        let temp_path = parent.join(temp_file_name(file_name, rand::random::<u64>()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => return Ok((temp_path, file)),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not create unique metrics temp file",
    ))
}

fn temp_file_name(file_name: &OsStr, nonce: u64) -> OsString {
    let mut temp_name = OsString::from(".");
    temp_name.push(file_name);
    temp_name.push(format!(".{nonce:016x}.tmp"));
    temp_name
}

fn write_metrics_json(file: &mut File, json: &[u8]) -> std::io::Result<()> {
    file.write_all(json)?;
    file.write_all(b"\n")?;
    file.sync_all()
}

#[cfg(test)]
mod tests;
