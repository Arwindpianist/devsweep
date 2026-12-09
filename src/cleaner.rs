//! Interactive and non-interactive deletion of scanned artifacts.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use clap::ValueEnum;
use inquire::{Confirm, MultiSelect};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::display::{format_bytes, total_bytes};
use crate::scanner::ArtifactMatch;

#[derive(Debug, Clone)]
pub struct DeleteOutcome {
    pub path: PathBuf,
    pub bytes: u64,
    pub error: Option<String>,
}

impl DeleteOutcome {
    pub fn ok(&self) -> bool {
        self.error.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeleteMode {
    /// One folder at a time — predictable disk/AV load.
    #[default]
    Single,
    /// Concurrent removals on a bounded worker pool.
    Parallel,
}

impl DeleteMode {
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
                "Parallel delete increases concurrent disk I/O and antivirus activity — prefer Single on low-core machines or busy systems.",
            ),
            Self::Single => None,
        }
    }
}

impl std::fmt::Display for DeleteMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone)]
pub enum DeleteProgress {
    Started {
        total: usize,
        mode: DeleteMode,
    },
    ItemDone {
        outcome: DeleteOutcome,
        completed: usize,
        total: usize,
        freed: u64,
        failed: usize,
        current: String,
    },
    Finished {
        ok: usize,
        failed: usize,
        freed: u64,
        elapsed: Duration,
        last_error: Option<String>,
        mode: DeleteMode,
    },
}

#[derive(Debug, Clone)]
pub struct DeleteTarget {
    pub path: PathBuf,
    pub known_bytes: Option<u64>,
}

pub fn clean_interactive(matches: Vec<ArtifactMatch>, mode: DeleteMode) -> Result<()> {
    if matches.is_empty() {
        println!("Nothing to clean.");
        return Ok(());
    }

    let labels: Vec<String> = matches
        .iter()
        .map(|m| {
            format!(
                "{:<12} {:>10}  {}",
                m.kind.as_str(),
                format_bytes(m.size_bytes),
                m.path.display()
            )
        })
        .collect();

    let selected_labels = MultiSelect::new(
        "Select artifacts to delete (space to toggle, enter to confirm):",
        labels.clone(),
    )
    .with_all_selected_by_default()
    .prompt()?;

    if selected_labels.is_empty() {
        println!("No artifacts selected. Aborting.");
        return Ok(());
    }

    let selected: Vec<&ArtifactMatch> = matches
        .iter()
        .zip(labels.iter())
        .filter_map(|(m, label)| selected_labels.contains(label).then_some(m))
        .collect();

    let reclaimable: u64 = selected.iter().map(|m| m.size_bytes).sum();
    let confirmed = Confirm::new(&format!(
        "Permanently delete {} path(s) ({}) with {} mode?",
        selected.len(),
        format_bytes(reclaimable),
        mode
    ))
    .with_default(false)
    .prompt()?;

    if !confirmed {
        println!("Cancelled. No files were deleted.");
        return Ok(());
    }

    let targets: Vec<DeleteTarget> = selected
        .into_iter()
        .map(|m| DeleteTarget {
            path: m.path.clone(),
            known_bytes: Some(m.size_bytes),
        })
        .collect();
    run_delete_blocking(&targets, mode)
}

pub fn clean_all(matches: &[ArtifactMatch], mode: DeleteMode) -> Result<()> {
    if matches.is_empty() {
        println!("Nothing to clean.");
        return Ok(());
    }

    println!(
        "Deleting {} path(s) ({}) in {} mode without further prompts…",
        matches.len(),
        format_bytes(total_bytes(matches)),
        mode
    );

    let targets: Vec<DeleteTarget> = matches
        .iter()
        .map(|m| DeleteTarget {
            path: m.path.clone(),
            known_bytes: Some(m.size_bytes),
        })
        .collect();
    run_delete_blocking(&targets, mode)
}

fn run_delete_blocking(targets: &[DeleteTarget], mode: DeleteMode) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();
    spawn_delete(targets.to_vec(), mode, tx);

    let mut failed = 0usize;
    while let Ok(msg) = rx.recv() {
        match msg {
            DeleteProgress::ItemDone { outcome, .. } => match &outcome.error {
                None => println!(
                    "  freed {:>10}  {}",
                    format_bytes(outcome.bytes),
                    outcome.path.display()
                ),
                Some(err) => {
                    eprintln!(
                        "  failed {:>10}  {}: {err}",
                        format_bytes(outcome.bytes),
                        outcome.path.display()
                    );
                    failed += 1;
                }
            },
            DeleteProgress::Finished {
                ok,
                failed: f,
                freed,
                elapsed,
                mode,
                ..
            } => {
                println!(
                    "Done. Removed {ok} path(s), freed {}, {f} failure(s) in {} [{}].",
                    format_bytes(freed),
                    crate::scanner::format_duration(elapsed),
                    mode
                );
                failed = f;
            }
            DeleteProgress::Started { .. } => {}
        }
    }

    if failed > 0 {
        bail!("{failed} path(s) could not be removed");
    }
    Ok(())
}

/// Spawn a background delete job that streams [`DeleteProgress`] to `tx`.
pub fn spawn_delete(targets: Vec<DeleteTarget>, mode: DeleteMode, tx: Sender<DeleteProgress>) {
    thread::spawn(move || {
        let started = Instant::now();
        let total = targets.len();
        let _ = tx.send(DeleteProgress::Started { total, mode });

        let (ok, failed, freed, last_error) = match mode {
            DeleteMode::Single => delete_single(&targets, total, &tx),
            DeleteMode::Parallel => delete_parallel(&targets, total, &tx),
        };

        let _ = tx.send(DeleteProgress::Finished {
            ok,
            failed,
            freed,
            elapsed: started.elapsed(),
            last_error,
            mode,
        });
    });
}

fn delete_single(
    targets: &[DeleteTarget],
    total: usize,
    tx: &Sender<DeleteProgress>,
) -> (usize, usize, u64, Option<String>) {
    let mut ok = 0usize;
    let mut failed = 0usize;
    let mut freed = 0u64;
    let mut last_error = None;

    for (i, target) in targets.iter().enumerate() {
        let outcome = delete_one(&target.path, target.known_bytes);
        if outcome.ok() {
            ok += 1;
            freed += outcome.bytes;
        } else {
            failed += 1;
            last_error = Some(format!(
                "{}: {}",
                outcome.path.display(),
                outcome.error.as_deref().unwrap_or("unknown")
            ));
        }
        let completed = i + 1;
        let current = outcome.path.display().to_string();
        let _ = tx.send(DeleteProgress::ItemDone {
            outcome,
            completed,
            total,
            freed,
            failed,
            current,
        });
    }

    (ok, failed, freed, last_error)
}

fn delete_parallel(
    targets: &[DeleteTarget],
    total: usize,
    tx: &Sender<DeleteProgress>,
) -> (usize, usize, u64, Option<String>) {
    let ok = AtomicUsize::new(0);
    let failed = AtomicUsize::new(0);
    let freed = AtomicU64::new(0);
    let completed = AtomicUsize::new(0);
    let last_error: Mutex<Option<String>> = Mutex::new(None);

    let threads = recommended_delete_threads();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap_or_else(|_| rayon::ThreadPoolBuilder::new().build().expect("rayon pool"));

    pool.install(|| {
        targets.par_iter().for_each(|target| {
            let outcome = delete_one(&target.path, target.known_bytes);
            let mut local_freed = freed.load(Ordering::Relaxed);
            let mut local_failed = failed.load(Ordering::Relaxed);
            if outcome.ok() {
                ok.fetch_add(1, Ordering::Relaxed);
                local_freed = freed.fetch_add(outcome.bytes, Ordering::Relaxed) + outcome.bytes;
            } else {
                local_failed = failed.fetch_add(1, Ordering::Relaxed) + 1;
                if let Ok(mut guard) = last_error.lock() {
                    *guard = Some(format!(
                        "{}: {}",
                        outcome.path.display(),
                        outcome.error.as_deref().unwrap_or("unknown")
                    ));
                }
            }
            let done = completed.fetch_add(1, Ordering::Relaxed) + 1;
            let current = outcome.path.display().to_string();
            let _ = tx.send(DeleteProgress::ItemDone {
                outcome,
                completed: done,
                total,
                freed: local_freed,
                failed: local_failed,
                current,
            });
        });
    });

    (
        ok.load(Ordering::Relaxed),
        failed.load(Ordering::Relaxed),
        freed.load(Ordering::Relaxed),
        last_error.into_inner().unwrap_or(None),
    )
}

pub fn delete_one(path: &Path, known_bytes: Option<u64>) -> DeleteOutcome {
    let bytes = known_bytes.unwrap_or_else(|| dir_size_lossy(path));
    let error = match fs::remove_dir_all(path) {
        Ok(()) => None,
        Err(err) => Some(err.to_string()),
    };
    DeleteOutcome {
        path: path.to_path_buf(),
        bytes,
        error,
    }
}

fn recommended_delete_threads() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(2, 8)
}

fn dir_size_lossy(path: &Path) -> u64 {
    let mut total = 0u64;
    for entry in walkdir::WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                total += meta.len();
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_mode_cycles() {
        assert_eq!(DeleteMode::Single.cycle(), DeleteMode::Parallel);
        assert_eq!(DeleteMode::Parallel.cycle(), DeleteMode::Single);
    }
}
