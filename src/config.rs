//! Local persistence for scan/delete preferences and the optional size cache.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::cleaner::DeleteMode;
use crate::scanner::ScanMode;

const APP_DIR: &str = "devsweep";
const CONFIG_FILE: &str = "config.json";
const CACHE_FILE: &str = "size_cache.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub scan_mode: ScanMode,
    #[serde(default)]
    pub delete_mode: DeleteMode,
    #[serde(default = "default_true")]
    pub size_cache: bool,
}

fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            scan_mode: ScanMode::Single,
            delete_mode: DeleteMode::Single,
            size_cache: true,
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SizeCache {
    pub entries: HashMap<String, CacheEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub mtime_secs: u64,
    pub size_bytes: u64,
}

pub fn app_dir() -> Result<PathBuf> {
    let dirs =
        directories_next::BaseDirs::new().context("could not locate a local data directory")?;
    Ok(dirs.data_local_dir().join(APP_DIR))
}

pub fn load_config() -> AppConfig {
    let path = match app_dir() {
        Ok(dir) => dir.join(CONFIG_FILE),
        Err(_) => return AppConfig::default(),
    };
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(cfg: &AppConfig) -> Result<()> {
    let dir = app_dir()?;
    fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
    let path = dir.join(CONFIG_FILE);
    let text = serde_json::to_string_pretty(cfg)?;
    fs::write(&path, text).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

pub fn load_size_cache() -> SizeCache {
    let path = match app_dir() {
        Ok(dir) => dir.join(CACHE_FILE),
        Err(_) => return SizeCache::default(),
    };
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => SizeCache::default(),
    }
}

pub fn save_size_cache(cache: &SizeCache) -> Result<()> {
    let dir = app_dir()?;
    fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
    let path = dir.join(CACHE_FILE);
    let text = serde_json::to_string(cache)?;
    fs::write(&path, text).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

impl SizeCache {
    pub fn lookup(&self, path: &Path, mtime_secs: u64) -> Option<u64> {
        let key = path_key(path);
        self.entries.get(&key).and_then(|e| {
            if e.mtime_secs == mtime_secs {
                Some(e.size_bytes)
            } else {
                None
            }
        })
    }

    pub fn insert(&mut self, path: &Path, mtime_secs: u64, size_bytes: u64) {
        self.entries.insert(
            path_key(path),
            CacheEntry {
                mtime_secs,
                size_bytes,
            },
        );
    }

    pub fn remove(&mut self, path: &Path) {
        self.entries.remove(&path_key(path));
    }
}

fn path_key(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string()
}
