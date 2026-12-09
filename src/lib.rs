//! # rdevsweep
//!
//! Library crate behind the **`devsweep`** CLI/TUI — a fast parallel sweeper for
//! heavy developer build artifacts (`node_modules`, `target`, `.next`, caches).
//!
//! By [Arwindpianist Multimedia & Consulting (ADPMC)](https://devsweep.arwindpianist.com).
//!
//! The installed binary is named `devsweep` (`cargo install rdevsweep`).

pub mod cleaner;
pub mod config;
pub mod display;
pub mod scanner;
pub mod screenshot;
pub mod tui;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use clap::Parser;

use cleaner::DeleteMode;
use scanner::{ScanMode, ScanOptions};

/// Fast parallel TUI & CLI developer artifact sweeper by ADPMC.
#[derive(Debug, Parser)]
#[command(
    name = "devsweep",
    version,
    author = "Arwindpianist Multimedia & Consulting (ADPMC) <arwin@arwindpianist.com>",
    about = "Scan and clean heavy development build artifacts and caches",
    long_about = "devsweep finds and cleans heavy development build artifacts \
(node_modules, target, .next, dist, build, .turbo, .cache).\n\n\
Developed by Arwindpianist Multimedia & Consulting (ADPMC)\n\
Contact: arwin@arwindpianist.com\n\
Homepage: https://devsweep.arwindpianist.com",
    after_help = "\
EXAMPLES:
  devsweep
      Open the interactive hub + folder browser (recommended).

  devsweep --scan-mode parallel --all ~/projects
  devsweep --delete-mode parallel --yes --min-days 30 ~/old
  devsweep --scan-mode single --dry-run .
  devsweep --demo-screenshots

SCAN MODE:
  single (default)   Sequential walkdir — safer on low-core / busy machines.
  parallel           jwalk + rayon — faster on huge trees; may spike CPU/disk I/O.
  (CLI --scan-mode is session-only; TUI toggles persist to config.)

DELETE MODE:
  single (default)   Remove one artifact at a time — safer on low-core / busy PCs.
  parallel           Concurrent removals (bounded pool) — faster on multi-core + SSD;
                     increases disk I/O and antivirus activity. Use at your own risk
                     on lower-compute machines.
  (CLI --delete-mode is session-only; TUI toggles persist to config.)

TUI (default):
  Browse folders, scan, then delete interactively.
  Hub: p cycles scan mode, D cycles delete mode (both persisted).
  P or F12 captures a PNG screenshot into assets/screenshots/.

CREDITS:
  Arwindpianist Multimedia & Consulting (ADPMC)
  arwin@arwindpianist.com
  https://devsweep.arwindpianist.com
"
)]
pub struct Cli {
    /// Directories to scan / queue in the TUI (defaults to current directory for non-TUI modes).
    pub paths: Vec<PathBuf>,

    /// Only include artifacts whose project/artifact mtime is at least this many days old.
    #[arg(long, default_value_t = 14)]
    pub min_days: u64,

    /// Include recently modified projects too (overrides the age gate).
    #[arg(long)]
    pub all: bool,

    /// Enter the inquire-based selection & deletion flow (non-TUI).
    #[arg(long)]
    pub clean: bool,

    /// Non-interactive delete of every match. Must be passed explicitly.
    #[arg(long)]
    pub yes: bool,

    /// Preview only — print the table and never delete.
    #[arg(long)]
    pub dry_run: bool,

    /// Emit a machine-readable JSON summary instead of the table / TUI.
    #[arg(long)]
    pub json: bool,

    /// Force the interactive Terminal UI (also the default when no output/delete flags are set).
    #[arg(long)]
    pub tui: bool,

    /// Filesystem walk strategy for this run only (does not update saved config).
    /// WARNING: parallel can spike CPU/disk contention on low-core or busy machines.
    #[arg(long, value_enum)]
    pub scan_mode: Option<ScanMode>,

    /// Deletion strategy for this run only (does not update saved config).
    /// WARNING: parallel increases concurrent disk I/O and antivirus activity.
    #[arg(long, value_enum)]
    pub delete_mode: Option<DeleteMode>,

    /// Disable the on-disk size cache (always re-measure artifact trees).
    #[arg(long)]
    pub no_cache: bool,

    /// Render marketing TUI screenshots into `./assets/screenshots/` (or cwd) and exit.
    #[arg(long)]
    pub demo_screenshots: bool,
}

/// Parse CLI arguments and run the selected scan / TUI / clean flow.
pub fn run() -> Result<()> {
    let cli = Cli::parse();

    if cli.demo_screenshots {
        let dir = screenshot::ensure_screenshots_dir()?;
        tui::generate_demo_screenshots(&dir)?;
        println!(
            "Wrote demo screenshots to {}",
            screenshot::display_path(&dir)
        );
        return Ok(());
    }

    if cli.yes && cli.dry_run {
        bail!("--yes and --dry-run cannot be used together");
    }
    if cli.clean && cli.yes {
        bail!("use either --clean (interactive) or --yes (non-interactive), not both");
    }
    if cli.json && (cli.yes || cli.clean) {
        bail!("--json cannot be combined with --yes or --clean");
    }
    if cli.tui && (cli.json || cli.yes || cli.dry_run || cli.clean) {
        bail!("--tui cannot be combined with --json, --yes, --dry-run, or --clean");
    }

    let mut cfg = config::load_config();
    // CLI mode flags are session-only; TUI toggles persist via config.
    if let Some(mode) = cli.scan_mode {
        cfg.scan_mode = mode;
    }
    if let Some(mode) = cli.delete_mode {
        cfg.delete_mode = mode;
    }
    if cli.no_cache {
        cfg.size_cache = false;
    }

    if cfg.scan_mode == ScanMode::Parallel {
        if let Some(warn) = cfg.scan_mode.warning() {
            eprintln!("note: {warn}");
        }
    }
    if cfg.delete_mode == DeleteMode::Parallel {
        if let Some(warn) = cfg.delete_mode.warning() {
            eprintln!("note: {warn}");
        }
    }

    let min_days = if cli.all { 0 } else { cli.min_days };

    let use_tui = cli.tui || !(cli.dry_run || cli.json || cli.yes || cli.clean);

    if use_tui {
        return tui::run(cli.paths, min_days, cli.all, cfg);
    }

    let paths = if cli.paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        cli.paths
    };
    validate_roots(&paths)?;

    let opts = ScanOptions {
        mode: cfg.scan_mode,
        min_days,
        include_all: cli.all,
        use_cache: cfg.size_cache,
    };
    let report = scanner::scan(&paths, &opts)?;

    if !cli.json {
        eprintln!(
            "scan {} ({}) — {} hit(s), {} miss(es)",
            scanner::format_duration(report.duration),
            report.mode,
            report.cache_hits,
            report.cache_misses
        );
    }

    if cli.json {
        display::print_json(&report.matches)?;
        return Ok(());
    }

    display::print_table(&report.matches);

    if cli.dry_run || !(cli.clean || cli.yes) {
        if cli.dry_run && !report.matches.is_empty() {
            println!(
                "\nDry run only. Re-run with `devsweep` for the TUI, --clean for prompts, or --yes to delete all."
            );
        }
        return Ok(());
    }

    if cli.yes {
        cleaner::clean_all(&report.matches, cfg.delete_mode)?;
    } else {
        cleaner::clean_interactive(report.matches, cfg.delete_mode)?;
    }

    Ok(())
}

/// Process-entry helper used by the `devsweep` binary.
pub fn main_exit_code() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn validate_roots(paths: &[PathBuf]) -> Result<()> {
    for path in paths {
        if !path.exists() {
            bail!(
                "path not found: {}\n\n\
                 Tip: `devsweep some-folder` scans that folder.\n\
                 Use `devsweep` with no args to open the TUI,\n\
                 or `devsweep C:\\real\\folder` / `devsweep ~/projects`.",
                path.display()
            );
        }
        if !path.is_dir() {
            bail!("not a directory: {}", path.display());
        }
        std::fs::metadata(path).with_context(|| format!("cannot access {}", path.display()))?;
    }
    Ok(())
}
