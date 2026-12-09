//! Directory walker that finds reclaimable development artifacts.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use clap::ValueEnum;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::config::{self, SizeCache};

/// Kinds of heavy build/cache directories we know how to reclaim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    NodeModules,
    Next,
    Target,
    Dist,
    Build,
    Turbo,
    Cache,
}

impl ArtifactKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NodeModules => "node_modules",
            Self::Next => ".next",
            Self::Target => "target",
            Self::Dist => "dist",
            Self::Build => "build",
            Self::Turbo => ".turbo",
            Self::Cache => ".cache",
        }
    }
}

impl std::fmt::Display for ArtifactKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Filesystem walk strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum, Default)]
#[serde(rename_all = "snake_case")]
pub enum ScanMode {
    /// Sequential walkdir.
    #[default]
    #[value(alias = "walkdir")]
    Single,
    /// Parallel jwalk + rayon sizing.
    #[value(alias = "jwalk")]
    Parallel,
}

impl ScanMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Parallel => "parallel",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Single => Self::Parallel,
            Self::Parallel => Self::Single,
        }
    }

    pub fn warning(self) -> Option<&'static str> {
        match self {
            Self::Parallel => Some(
                "Parallel mode can spike CPU/disk I/O — prefer Single on low-core or busy machines.",
            ),
            Self::Single => None,
        }
    }
}

impl std::fmt::Display for ScanMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One matched reclaimable directory, with size and age metadata.
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactMatch {
    pub path: PathBuf,
    pub kind: ArtifactKind,
    pub size_bytes: u64,
    pub age_days: u64,
}

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub mode: ScanMode,
    pub min_days: u64,
    pub include_all: bool,
    pub use_cache: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            mode: ScanMode::Single,
            min_days: 14,
            include_all: false,
            use_cache: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScanReport {
    pub matches: Vec<ArtifactMatch>,
    pub duration: Duration,
    pub mode: ScanMode,
    pub cache_hits: usize,
    pub cache_misses: usize,
}

/// Scan `roots` and return matches plus timing / cache stats.
pub fn scan(roots: &[PathBuf], opts: &ScanOptions) -> Result<ScanReport> {
    let started = Instant::now();
    let mut cache = if opts.use_cache {
        config::load_size_cache()
    } else {
        SizeCache::default()
    };

    let mut found: Vec<(PathBuf, ArtifactKind, u64)> = Vec::new();
    for root in roots {
        match opts.mode {
            ScanMode::Single => discover_single(root.as_path(), opts, &mut found)?,
            ScanMode::Parallel => discover_parallel(root.as_path(), opts, &mut found)?,
        }
    }
    let found = dedupe_found(found);

    let (sized, hits, misses) = size_artifacts(&found, opts.mode, opts.use_cache, &mut cache)?;

    if opts.use_cache {
        let _ = config::save_size_cache(&cache);
    }

    let mut matches = sized;
    matches.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes).then(a.path.cmp(&b.path)));

    Ok(ScanReport {
        matches,
        duration: started.elapsed(),
        mode: opts.mode,
        cache_hits: hits,
        cache_misses: misses,
    })
}

/// Human-readable duration for status bars (`840ms`, `1.42s`).
pub fn format_duration(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{:.2}s", d.as_secs_f64())
    } else {
        let secs = d.as_secs();
        format!("{}m{:02}s", secs / 60, secs % 60)
    }
}

struct Candidate {
    path: PathBuf,
    kind: ArtifactKind,
    age_days: u64,
}

fn discover_single(
    root: &Path,
    opts: &ScanOptions,
    out: &mut Vec<(PathBuf, ArtifactKind, u64)>,
) -> Result<()> {
    let mut walker = WalkDir::new(root).follow_links(false).into_iter();

    while let Some(entry) = walker.next() {
        let entry = entry.with_context(|| format!("failed walking {}", root.display()))?;
        if !entry.file_type().is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy();
        if name == ".git" {
            walker.skip_current_dir();
            continue;
        }

        let Some(kind) = classify_artifact(entry.path()) else {
            continue;
        };

        walker.skip_current_dir();

        let age_days = artifact_age_days(entry.path()).unwrap_or(0);
        if !opts.include_all && age_days < opts.min_days {
            continue;
        }

        out.push((entry.path().to_path_buf(), kind, age_days));
    }

    Ok(())
}

fn discover_parallel(
    root: &Path,
    opts: &ScanOptions,
    out: &mut Vec<(PathBuf, ArtifactKind, u64)>,
) -> Result<()> {
    let walker = jwalk::WalkDir::new(root)
        .follow_links(false)
        .skip_hidden(false)
        .process_read_dir(|_depth, _path, _state, children| {
            for child in children.iter_mut().flatten() {
                if !child.file_type.is_dir() {
                    continue;
                }
                let name = child.file_name.to_string_lossy();
                if name == ".git" {
                    child.read_children = None;
                    continue;
                }
                let path = child.parent_path.join(&child.file_name);
                if classify_artifact(&path).is_some() {
                    child.read_children = None;
                }
            }
        });

    for entry in walker {
        let entry = entry.with_context(|| format!("failed walking {}", root.display()))?;
        if !entry.file_type().is_dir() {
            continue;
        }
        let path = entry.path();
        let Some(kind) = classify_artifact(&path) else {
            continue;
        };
        let age_days = artifact_age_days(&path).unwrap_or(0);
        if !opts.include_all && age_days < opts.min_days {
            continue;
        }
        out.push((path, kind, age_days));
    }

    Ok(())
}

fn size_artifacts(
    found: &[(PathBuf, ArtifactKind, u64)],
    mode: ScanMode,
    use_cache: bool,
    cache: &mut SizeCache,
) -> Result<(Vec<ArtifactMatch>, usize, usize)> {
    let candidates: Vec<Candidate> = found
        .iter()
        .map(|(path, kind, age)| Candidate {
            path: path.clone(),
            kind: *kind,
            age_days: *age,
        })
        .collect();

    let results: Vec<(ArtifactMatch, bool)> = match mode {
        ScanMode::Single => candidates
            .iter()
            .map(|c| size_one(c, use_cache, cache))
            .collect::<Result<Vec<_>>>()?,
        ScanMode::Parallel => {
            let cache_snap = cache.clone();
            let partial: Result<Vec<_>> = candidates
                .par_iter()
                .map(|c| size_one_readonly(c, use_cache, &cache_snap))
                .collect();
            let partial = partial?;
            for (m, hit, mtime) in &partial {
                if !hit {
                    cache.insert(&m.path, *mtime, m.size_bytes);
                }
            }
            partial.into_iter().map(|(m, hit, _)| (m, hit)).collect()
        }
    };

    let mut hits = 0usize;
    let mut misses = 0usize;
    let matches = results
        .into_iter()
        .map(|(m, hit)| {
            if hit {
                hits += 1;
            } else {
                misses += 1;
            }
            m
        })
        .collect();

    Ok((matches, hits, misses))
}

fn size_one(
    c: &Candidate,
    use_cache: bool,
    cache: &mut SizeCache,
) -> Result<(ArtifactMatch, bool)> {
    let mtime = mtime_secs(&c.path).unwrap_or(0);
    if use_cache {
        if let Some(size) = cache.lookup(&c.path, mtime) {
            return Ok((
                ArtifactMatch {
                    path: c.path.clone(),
                    kind: c.kind,
                    size_bytes: size,
                    age_days: c.age_days,
                },
                true,
            ));
        }
    }

    let size_bytes =
        dir_size_single(&c.path).with_context(|| format!("failed sizing {}", c.path.display()))?;
    if use_cache {
        cache.insert(&c.path, mtime, size_bytes);
    }
    Ok((
        ArtifactMatch {
            path: c.path.clone(),
            kind: c.kind,
            size_bytes,
            age_days: c.age_days,
        },
        false,
    ))
}

fn size_one_readonly(
    c: &Candidate,
    use_cache: bool,
    cache: &SizeCache,
) -> Result<(ArtifactMatch, bool, u64)> {
    let mtime = mtime_secs(&c.path).unwrap_or(0);
    if use_cache {
        if let Some(size) = cache.lookup(&c.path, mtime) {
            return Ok((
                ArtifactMatch {
                    path: c.path.clone(),
                    kind: c.kind,
                    size_bytes: size,
                    age_days: c.age_days,
                },
                true,
                mtime,
            ));
        }
    }

    let size_bytes = dir_size_parallel(&c.path)
        .with_context(|| format!("failed sizing {}", c.path.display()))?;
    Ok((
        ArtifactMatch {
            path: c.path.clone(),
            kind: c.kind,
            size_bytes,
            age_days: c.age_days,
        },
        false,
        mtime,
    ))
}

fn dedupe_found(found: Vec<(PathBuf, ArtifactKind, u64)>) -> Vec<(PathBuf, ArtifactKind, u64)> {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(found.len());
    for (path, kind, age) in found {
        let key = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if seen.insert(key) {
            out.push((path, kind, age));
        }
    }
    out
}

fn classify_artifact(path: &Path) -> Option<ArtifactKind> {
    let name = path.file_name()?.to_str()?;
    let parent = path.parent()?;

    if is_protected_cache_path(path) {
        return None;
    }

    match name {
        "node_modules" if parent.join("package.json").is_file() => Some(ArtifactKind::NodeModules),
        ".next" if is_next_project(parent) => Some(ArtifactKind::Next),
        "target" if parent.join("Cargo.toml").is_file() => Some(ArtifactKind::Target),
        "dist" if is_js_or_python_project(parent) => Some(ArtifactKind::Dist),
        "build" if is_js_or_python_project(parent) => Some(ArtifactKind::Build),
        ".turbo" if is_turbo_project(parent) => Some(ArtifactKind::Turbo),
        ".cache" if is_js_or_python_project(parent) => Some(ArtifactKind::Cache),
        _ => None,
    }
}

fn is_js_or_python_project(dir: &Path) -> bool {
    dir.join("package.json").is_file() || dir.join("pyproject.toml").is_file()
}

fn is_next_project(dir: &Path) -> bool {
    dir.join("package.json").is_file()
        || dir.join("next.config.js").is_file()
        || dir.join("next.config.mjs").is_file()
        || dir.join("next.config.ts").is_file()
        || dir.join("next.config.cjs").is_file()
}

fn is_turbo_project(dir: &Path) -> bool {
    dir.join("package.json").is_file() || dir.join("turbo.json").is_file()
}

/// Refuse home/system cache roots that are not project-local.
fn is_protected_cache_path(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if !matches!(name, ".cache" | "Caches" | "cache") {
        return false;
    }

    if let Some(home) = directories_next::BaseDirs::new().map(|d| d.home_dir().to_path_buf()) {
        if path == home.join(".cache") || path == home.join("Library").join("Caches") {
            return true;
        }
        if let Ok(canon) = fs::canonicalize(path) {
            if canon == home.join(".cache") || canon == home.join("Library").join("Caches") {
                return true;
            }
        }
    }

    // Absolute Unix system caches.
    matches!(
        path.to_string_lossy().as_ref(),
        "/var/cache" | "/var/tmp" | "/tmp"
    )
}

fn artifact_age_days(path: &Path) -> Result<u64> {
    let project = path.parent().unwrap_or(path);
    let mtime = latest_mtime(&[project, path])?;
    let elapsed = SystemTime::now()
        .duration_since(mtime)
        .unwrap_or(Duration::ZERO);
    Ok(elapsed.as_secs() / 86_400)
}

fn latest_mtime(paths: &[&Path]) -> Result<SystemTime> {
    let mut best = UNIX_EPOCH;
    for path in paths {
        let meta = fs::metadata(path)
            .with_context(|| format!("failed reading metadata for {}", path.display()))?;
        let modified = meta
            .modified()
            .with_context(|| format!("mtime unavailable for {}", path.display()))?;
        if modified > best {
            best = modified;
        }
    }
    Ok(best)
}

fn mtime_secs(path: &Path) -> Result<u64> {
    let modified = fs::metadata(path)?.modified()?;
    Ok(modified
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs())
}

fn dir_size_single(path: &Path) -> Result<u64> {
    let mut total = 0u64;
    for entry in WalkDir::new(path).follow_links(false) {
        let entry = entry?;
        if entry.file_type().is_file() {
            total += entry.metadata()?.len();
        }
    }
    Ok(total)
}

fn dir_size_parallel(path: &Path) -> Result<u64> {
    let mut total = 0u64;
    for entry in jwalk::WalkDir::new(path)
        .follow_links(false)
        .skip_hidden(false)
    {
        let entry = entry?;
        if entry.file_type().is_file() {
            total += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    Ok(total)
}

/// Drop a path from the size cache after a successful delete.
pub fn invalidate_cached_path(path: &Path) {
    let mut cache = config::load_size_cache();
    cache.remove(path);
    let _ = config::save_size_cache(&cache);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn classifies_node_modules_only_with_package_json() {
        let dir = std::env::temp_dir().join("devsweep_test_node");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("node_modules")).unwrap();
        assert!(classify_artifact(&dir.join("node_modules")).is_none());
        File::create(dir.join("package.json"))
            .unwrap()
            .write_all(b"{}")
            .unwrap();
        assert_eq!(
            classify_artifact(&dir.join("node_modules")),
            Some(ArtifactKind::NodeModules)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ignores_stray_next_and_cache_without_project_markers() {
        let dir = std::env::temp_dir().join("devsweep_test_stray");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(".next")).unwrap();
        fs::create_dir_all(dir.join(".cache")).unwrap();
        fs::create_dir_all(dir.join(".turbo")).unwrap();
        assert!(classify_artifact(&dir.join(".next")).is_none());
        assert!(classify_artifact(&dir.join(".cache")).is_none());
        assert!(classify_artifact(&dir.join(".turbo")).is_none());

        File::create(dir.join("package.json"))
            .unwrap()
            .write_all(b"{}")
            .unwrap();
        assert_eq!(
            classify_artifact(&dir.join(".next")),
            Some(ArtifactKind::Next)
        );
        assert_eq!(
            classify_artifact(&dir.join(".cache")),
            Some(ArtifactKind::Cache)
        );
        assert_eq!(
            classify_artifact(&dir.join(".turbo")),
            Some(ArtifactKind::Turbo)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dedupes_overlapping_paths() {
        let dir = std::env::temp_dir().join("devsweep_test_dedupe");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("proj").join("node_modules");
        fs::create_dir_all(&a).unwrap();
        File::create(dir.join("proj").join("package.json"))
            .unwrap()
            .write_all(b"{}")
            .unwrap();
        let found = vec![
            (a.clone(), ArtifactKind::NodeModules, 10),
            (a.clone(), ArtifactKind::NodeModules, 10),
        ];
        let deduped = dedupe_found(found);
        assert_eq!(deduped.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_mode_cycles() {
        assert_eq!(ScanMode::Single.cycle(), ScanMode::Parallel);
        assert_eq!(ScanMode::Parallel.cycle(), ScanMode::Single);
    }
}
