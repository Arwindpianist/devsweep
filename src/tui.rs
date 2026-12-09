//! Interactive Terminal UI for devsweep.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{stdin, stdout, IsTerminal};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::backend::TestBackend;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Cell, Clear, Gauge, HighlightSpacing, List, ListItem, ListState,
    Paragraph, Row, Table, TableState, Wrap,
};
use ratatui::{DefaultTerminal, Frame, Terminal};

use crate::cleaner::{self, DeleteMode, DeleteProgress, DeleteTarget};
use crate::config::{self, AppConfig};
use crate::display::format_bytes;
use crate::scanner::{self, ArtifactKind, ArtifactMatch, ScanMode, ScanOptions, ScanReport};
use crate::screenshot;

const ACCENT: Color = Color::Rgb(0xBD, 0x93, 0xF9);
const BG: Color = Color::Rgb(0x0D, 0x0D, 0x12);
const PANEL: Color = Color::Rgb(0x14, 0x14, 0x1C);
const BORDER: Color = Color::Rgb(0x3A, 0x3A, 0x4A);
const TEXT: Color = Color::Rgb(0xF8, 0xF8, 0xF2);
const MUTED: Color = Color::Rgb(0x88, 0x88, 0x99);
const WARN: Color = Color::Rgb(0xFF, 0xB8, 0x6C);
const DANGER: Color = Color::Rgb(0xFF, 0x55, 0x55);
const OK: Color = Color::Rgb(0x50, 0xFA, 0x7B);

const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Size,
    Age,
    Path,
}

impl SortMode {
    fn next(self) -> Self {
        match self {
            Self::Size => Self::Age,
            Self::Age => Self::Path,
            Self::Path => Self::Size,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Size => "Size",
            Self::Age => "Age",
            Self::Path => "Path",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HubAction {
    BrowseFolders,
    ScanCwd,
    ScanQueued,
    ScanWholePc,
    CycleScanMode,
    CycleDeleteMode,
    ToggleAll,
    MinDaysDown,
    MinDaysUp,
    ShowHelp,
    Quit,
}

impl HubAction {
    const ALL: [HubAction; 11] = [
        Self::BrowseFolders,
        Self::ScanCwd,
        Self::ScanQueued,
        Self::ScanWholePc,
        Self::CycleScanMode,
        Self::CycleDeleteMode,
        Self::ToggleAll,
        Self::MinDaysDown,
        Self::MinDaysUp,
        Self::ShowHelp,
        Self::Quit,
    ];

    fn label(self, app: &App) -> String {
        match self {
            Self::BrowseFolders => "▸  Browse folders on this PC…".into(),
            Self::ScanCwd => {
                let cwd = std::env::current_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| ".".into());
                format!("   Scan current directory   {cwd}")
            }
            Self::ScanQueued => {
                format!("   Scan queued folders      [{}]", app.queued_roots.len())
            }
            Self::ScanWholePc => {
                let roots = list_system_roots().len();
                format!("   Scan entire PC           ⚠ system roots [{roots}]")
            }
            Self::CycleScanMode => {
                let warn = if app.scan_mode == ScanMode::Parallel {
                    "  ⚠ I/O heavy"
                } else {
                    "  (safer)"
                };
                format!(
                    "   Scan mode                {}{warn}",
                    app.scan_mode.as_str()
                )
            }
            Self::CycleDeleteMode => {
                let warn = if app.delete_mode == DeleteMode::Parallel {
                    "  ⚠ I/O + AV heavy"
                } else {
                    "  (safer)"
                };
                format!(
                    "   Delete mode              {}{warn}",
                    app.delete_mode.as_str()
                )
            }
            Self::ToggleAll => {
                if app.include_all {
                    "   Age filter               ALL (recent included)".into()
                } else {
                    format!("   Age filter               min-days {}", app.min_days)
                }
            }
            Self::MinDaysDown => "   Decrease min-days        −1".into(),
            Self::MinDaysUp => "   Increase min-days        +1".into(),
            Self::ShowHelp => "   Help & keyboard cheat sheet".into(),
            Self::Quit => "   Quit".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoadingKind {
    Scanning,
    Rescanning,
    Deleting,
}

#[derive(Debug, Clone)]
struct LoadingView {
    kind: LoadingKind,
    title: String,
    detail: String,
    /// `(completed, total)` when known.
    progress: Option<(usize, usize)>,
    freed: u64,
    failures: usize,
}

#[derive(Debug, Clone)]
enum Mode {
    Hub,
    Help,
    Picker,
    /// Choose Single vs Parallel before a scan starts.
    ScanModePick {
        roots: Vec<PathBuf>,
        rescanning: bool,
        /// 0 = single, 1 = parallel
        cursor: usize,
    },
    /// Choose Single vs Parallel before deletion starts.
    DeleteModePick {
        targets: Vec<DeleteTarget>,
        /// 0 = single, 1 = parallel
        cursor: usize,
    },
    /// Confirm before walking every fixed/removable drive on this PC.
    WholePcConfirm,
    Artifacts,
    Confirm {
        scroll: usize,
    },
    Loading(LoadingView),
}

#[derive(Debug, Clone)]
struct RowItem {
    artifact: ArtifactMatch,
    selected: bool,
}

/// Visible rows in the artifacts pane (project headers + nested artifacts).
#[derive(Debug, Clone)]
enum TreeRow {
    Project {
        path: PathBuf,
        label: String,
        total_bytes: u64,
        child_indices: Vec<usize>,
        collapsed: bool,
    },
    Artifact {
        item_index: usize,
        is_last: bool,
    },
}

enum Job {
    Scan {
        rx: Receiver<Result<ScanReport, String>>,
        roots: Vec<PathBuf>,
        rescanning: bool,
    },
    Delete {
        rx: Receiver<DeleteProgress>,
        started: Instant,
    },
}

struct FolderPicker {
    cwd: Option<PathBuf>,
    entries: Vec<PathBuf>,
    filter: String,
    filter_focused: bool,
    list_state: ListState,
    marked: HashSet<PathBuf>,
}

impl FolderPicker {
    fn open(start: PathBuf) -> Self {
        let mut picker = Self {
            cwd: Some(start),
            entries: Vec::new(),
            filter: String::new(),
            filter_focused: false,
            list_state: ListState::default(),
            marked: HashSet::new(),
        };
        picker.refresh();
        picker
    }

    fn open_computer() -> Self {
        let mut picker = Self {
            cwd: None,
            entries: Vec::new(),
            filter: String::new(),
            filter_focused: false,
            list_state: ListState::default(),
            marked: HashSet::new(),
        };
        picker.refresh();
        picker
    }

    fn refresh(&mut self) {
        self.entries = match &self.cwd {
            None => list_system_roots(),
            Some(dir) => list_subdirs(dir),
        };
        self.apply_filter_keep_selection();
    }

    fn refresh_select_first(&mut self) {
        self.entries = match &self.cwd {
            None => list_system_roots(),
            Some(dir) => list_subdirs(dir),
        };
        self.select_first();
    }

    fn select_first(&mut self) {
        let mut state = ListState::default();
        if self.visible().is_empty() {
            self.list_state = state;
            return;
        }
        state.select(Some(0));
        self.list_state = state;
    }

    fn visible(&self) -> Vec<&PathBuf> {
        let needle = self.filter.to_lowercase();
        self.entries
            .iter()
            .filter(|p| {
                if needle.is_empty() {
                    return true;
                }
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.to_lowercase().contains(&needle))
                    .unwrap_or(false)
                    || p.to_string_lossy().to_lowercase().contains(&needle)
            })
            .collect()
    }

    fn apply_filter_keep_selection(&mut self) {
        let visible = self.visible();
        if visible.is_empty() {
            self.list_state.select(None);
        } else {
            let idx = self
                .list_state
                .selected()
                .unwrap_or(0)
                .min(visible.len() - 1);
            self.list_state.select(Some(idx));
        }
    }

    fn selected_path(&self) -> Option<PathBuf> {
        let visible = self.visible();
        let i = self.list_state.selected()?;
        visible.get(i).map(|p| (*p).clone())
    }

    fn move_sel(&mut self, delta: isize) {
        let len = self.visible().len() as isize;
        if len == 0 {
            self.list_state.select(None);
            return;
        }
        let cur = self.list_state.selected().unwrap_or(0) as isize;
        let next = (cur + delta).rem_euclid(len) as usize;
        self.list_state.select(Some(next));
    }

    fn enter_selected(&mut self) {
        if let Some(path) = self.selected_path() {
            self.cwd = Some(path);
            self.filter.clear();
            self.filter_focused = false;
            self.refresh_select_first();
        }
    }

    fn go_up(&mut self) {
        match &self.cwd {
            None => {}
            Some(dir) => {
                if let Some(parent) = dir.parent() {
                    if parent == dir.as_path() {
                        self.cwd = None;
                    } else {
                        self.cwd = Some(parent.to_path_buf());
                    }
                } else {
                    self.cwd = None;
                }
                self.filter.clear();
                self.refresh_select_first();
            }
        }
    }

    fn toggle_mark_selected(&mut self) {
        if let Some(path) = self.selected_path() {
            if !self.marked.remove(&path) {
                self.marked.insert(path);
            }
        }
    }

    fn mark_cwd(&mut self) {
        if let Some(cwd) = &self.cwd {
            self.marked.insert(cwd.clone());
        }
    }
}

struct App {
    roots: Vec<PathBuf>,
    queued_roots: Vec<PathBuf>,
    min_days: u64,
    include_all: bool,
    scan_mode: ScanMode,
    delete_mode: DeleteMode,
    use_cache: bool,
    last_scan: Option<(Duration, ScanMode, usize, usize)>,
    items: Vec<RowItem>,
    collapsed: HashSet<PathBuf>,
    table_state: TableState,
    hub_state: ListState,
    sort: SortMode,
    mode: Mode,
    return_mode: Mode,
    picker: FolderPicker,
    status: Option<(Style, String)>,
    job: Option<Job>,
    spinner_idx: usize,
    last_tick: Instant,
    pending_screenshot: bool,
}

/// Launch the interactive TUI.
pub fn run(
    initial_roots: Vec<PathBuf>,
    min_days: u64,
    include_all: bool,
    cfg: AppConfig,
) -> Result<()> {
    if !stdin().is_terminal() || !stdout().is_terminal() {
        bail!(
            "devsweep's TUI requires an interactive terminal (TTY).\n\
             Run it in a terminal app, or use non-TUI flags such as \
             `--dry-run`, `--json`, `--clean`, or `--yes`."
        );
    }

    let mut terminal = ratatui::init();
    let result = run_app(&mut terminal, initial_roots, min_days, include_all, cfg);
    ratatui::restore();
    result
}

fn run_app(
    terminal: &mut DefaultTerminal,
    initial_roots: Vec<PathBuf>,
    min_days: u64,
    include_all: bool,
    cfg: AppConfig,
) -> Result<()> {
    let mut app = App::new(initial_roots, min_days, include_all, cfg);

    loop {
        app.tick_spinner();
        let mut captured = None;
        terminal
            .draw(|frame| {
                app.render(frame);
                if app.pending_screenshot {
                    app.pending_screenshot = false;
                    captured = Some(frame.buffer_mut().clone());
                }
            })
            .context("failed drawing TUI frame")?;

        if let Some(buf) = captured {
            match screenshot::save_timestamped(&buf) {
                Ok(path) => {
                    app.status = Some((
                        Style::default().fg(OK),
                        format!("Saved screenshot to {}", screenshot::display_path(&path)),
                    ));
                }
                Err(err) => {
                    app.status = Some((
                        Style::default().fg(DANGER),
                        format!("Screenshot failed: {err:#}"),
                    ));
                }
            }
        }

        if app.job.is_some() {
            app.poll_job()?;
            if event::poll(Duration::from_millis(80)).unwrap_or(false) {
                if let Ok(Event::Key(key)) = event::read() {
                    if key.kind == KeyEventKind::Press {
                        if matches!(key.code, KeyCode::Char('P') | KeyCode::F(12)) {
                            app.pending_screenshot = true;
                        } else if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                            if let Mode::Loading(LoadingView { kind, .. }) = &app.mode {
                                if matches!(kind, LoadingKind::Scanning | LoadingKind::Rescanning) {
                                    app.cancel_job();
                                }
                            }
                        }
                    }
                }
            }
            continue;
        }

        let Event::Key(key) = event::read().context("failed reading terminal event")? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        if app.handle_key(key.code)? {
            break;
        }
    }

    Ok(())
}

/// Render marketing screenshots with sample data via [`TestBackend`].
pub fn generate_demo_screenshots(out_dir: &Path) -> Result<()> {
    fs::create_dir_all(out_dir).with_context(|| format!("create {}", out_dir.display()))?;

    write_demo_shot(out_dir, "overview.png", demo_hub())?;
    write_demo_shot(out_dir, "tree-view.png", demo_tree())?;
    write_demo_shot(out_dir, "confirm-modal.png", demo_confirm())?;
    Ok(())
}

fn write_demo_shot(out_dir: &Path, name: &str, mut app: App) -> Result<()> {
    let backend = TestBackend::new(100, 36);
    let mut terminal = Terminal::new(backend).context("create TestBackend terminal")?;
    terminal
        .draw(|frame| app.render(frame))
        .context("draw demo frame")?;
    let path = out_dir.join(name);
    screenshot::save_png(
        terminal.backend().buffer(),
        &path,
        screenshot::RenderOptions::default(),
    )?;
    println!("  wrote {}", screenshot::display_path(&path));
    Ok(())
}

fn demo_hub() -> App {
    let cfg = AppConfig {
        scan_mode: ScanMode::Single,
        delete_mode: DeleteMode::Single,
        size_cache: true,
    };
    let mut app = App::new(Vec::new(), 14, false, cfg);
    app.status = Some((
        Style::default().fg(MUTED),
        "devsweep • by Arwindpianist Multimedia & Consulting (ADPMC)".into(),
    ));
    app
}

fn demo_tree() -> App {
    let mut app = demo_hub();
    app.roots = vec![PathBuf::from(r"C:\Users\demo\projects")];
    app.items = demo_artifacts()
        .into_iter()
        .map(|artifact| RowItem {
            artifact,
            selected: false,
        })
        .collect();
    app.items[0].selected = true;
    app.items[2].selected = true;
    app.last_scan = Some((Duration::from_millis(842), ScanMode::Parallel, 4, 1));
    app.mode = Mode::Artifacts;
    app.table_state.select(Some(0));
    app.status = Some((
        Style::default().fg(OK),
        "Found 6 — 2.4 GiB in 842ms [parallel]  (cache 4/5 hit)".into(),
    ));
    app
}

fn demo_confirm() -> App {
    let mut app = demo_tree();
    for item in &mut app.items {
        item.selected = true;
    }
    app.mode = Mode::Confirm { scroll: 0 };
    app
}

fn demo_artifacts() -> Vec<ArtifactMatch> {
    vec![
        ArtifactMatch {
            path: PathBuf::from(r"C:\Users\demo\projects\webapp\node_modules"),
            kind: ArtifactKind::NodeModules,
            size_bytes: 1_480_000_000,
            age_days: 42,
        },
        ArtifactMatch {
            path: PathBuf::from(r"C:\Users\demo\projects\webapp\.next"),
            kind: ArtifactKind::Next,
            size_bytes: 420_000_000,
            age_days: 12,
        },
        ArtifactMatch {
            path: PathBuf::from(r"C:\Users\demo\projects\api\target"),
            kind: ArtifactKind::Target,
            size_bytes: 890_000_000,
            age_days: 30,
        },
        ArtifactMatch {
            path: PathBuf::from(r"C:\Users\demo\projects\dashboard\dist"),
            kind: ArtifactKind::Dist,
            size_bytes: 65_000_000,
            age_days: 18,
        },
        ArtifactMatch {
            path: PathBuf::from(r"C:\Users\demo\projects\dashboard\.turbo"),
            kind: ArtifactKind::Turbo,
            size_bytes: 28_000_000,
            age_days: 9,
        },
        ArtifactMatch {
            path: PathBuf::from(r"C:\Users\demo\projects\tools\.cache"),
            kind: ArtifactKind::Cache,
            size_bytes: 14_000_000,
            age_days: 21,
        },
    ]
}

impl App {
    fn new(initial_roots: Vec<PathBuf>, min_days: u64, include_all: bool, cfg: AppConfig) -> Self {
        let start = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut hub_state = ListState::default();
        hub_state.select(Some(0));

        let queued_roots: Vec<PathBuf> = initial_roots
            .into_iter()
            .filter(|p| p.as_os_str() != "." && p.exists())
            .collect();

        let mut status = if queued_roots.is_empty() {
            (
                Style::default().fg(MUTED),
                "Start with “Browse folders”, or scan the current directory.".into(),
            )
        } else {
            (
                Style::default().fg(OK),
                format!(
                    "{} path(s) queued from the CLI — choose “Scan queued”.",
                    queued_roots.len()
                ),
            )
        };
        if cfg.delete_mode == DeleteMode::Parallel {
            status = (
                Style::default().fg(WARN),
                "Delete mode: parallel — heavier disk I/O & antivirus activity.".into(),
            );
        } else if cfg.scan_mode == ScanMode::Parallel {
            status = (
                Style::default().fg(WARN),
                "Scan mode: parallel — can spike CPU/disk I/O on low-core machines.".into(),
            );
        }

        Self {
            roots: Vec::new(),
            queued_roots,
            min_days,
            include_all,
            scan_mode: cfg.scan_mode,
            delete_mode: cfg.delete_mode,
            use_cache: cfg.size_cache,
            last_scan: None,
            items: Vec::new(),
            collapsed: HashSet::new(),
            table_state: TableState::default(),
            hub_state,
            sort: SortMode::Size,
            mode: Mode::Hub,
            return_mode: Mode::Hub,
            picker: FolderPicker::open(start),
            status: Some(status),
            job: None,
            spinner_idx: 0,
            last_tick: Instant::now(),
            pending_screenshot: false,
        }
    }

    fn tick_spinner(&mut self) {
        if self.last_tick.elapsed() >= Duration::from_millis(80) {
            self.spinner_idx = (self.spinner_idx + 1) % SPINNER.len();
            self.last_tick = Instant::now();
        }
    }

    fn spinner(&self) -> &'static str {
        SPINNER[self.spinner_idx]
    }

    fn cancel_job(&mut self) {
        self.job = None;
        self.mode = self.return_mode.clone();
        self.status = Some((
            Style::default().fg(WARN),
            "Cancelled. (A background scan may still finish quietly.)".into(),
        ));
    }

    fn start_loading(&mut self, view: LoadingView) {
        if !matches!(self.mode, Mode::Loading(_)) {
            self.return_mode = match &self.mode {
                Mode::Confirm { .. } | Mode::DeleteModePick { .. } => Mode::Artifacts,
                Mode::ScanModePick { .. } | Mode::WholePcConfirm => self.return_mode.clone(),
                other => other.clone(),
            };
        }
        self.mode = Mode::Loading(view);
    }

    /// Open the Single/Parallel chooser before scanning.
    fn prompt_scan(&mut self, roots: Vec<PathBuf>, rescanning: bool) {
        for root in &roots {
            if !root.exists() {
                self.status = Some((
                    Style::default().fg(DANGER),
                    format!("Path not found: {}", root.display()),
                ));
                return;
            }
            if !root.is_dir() {
                self.status = Some((
                    Style::default().fg(DANGER),
                    format!("Not a directory: {}", root.display()),
                ));
                return;
            }
        }
        let cursor = if self.scan_mode == ScanMode::Parallel {
            1
        } else {
            0
        };
        if !matches!(self.mode, Mode::Loading(_)) {
            self.return_mode = match &self.mode {
                Mode::Confirm { .. } => Mode::Artifacts,
                Mode::ScanModePick { .. } | Mode::WholePcConfirm => Mode::Hub,
                other => other.clone(),
            };
        }
        self.mode = Mode::ScanModePick {
            roots,
            rescanning,
            cursor,
        };
    }

    fn begin_scan(&mut self, roots: Vec<PathBuf>, rescanning: bool) {
        let opts = ScanOptions {
            mode: self.scan_mode,
            min_days: if self.include_all { 0 } else { self.min_days },
            include_all: self.include_all,
            use_cache: self.use_cache,
        };
        let roots_for_thread = roots.clone();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = scanner::scan(&roots_for_thread, &opts).map_err(|e| format!("{e:#}"));
            let _ = tx.send(result);
        });

        self.job = Some(Job::Scan {
            rx,
            roots: roots.clone(),
            rescanning,
        });
        let mode_label = self.scan_mode.as_str();
        self.start_loading(LoadingView {
            kind: if rescanning {
                LoadingKind::Rescanning
            } else {
                LoadingKind::Scanning
            },
            title: if rescanning {
                format!("Rescanning… ({mode_label})")
            } else {
                format!("Scanning… ({mode_label})")
            },
            detail: format!("Walking {}", join_roots(&roots)),
            progress: None,
            freed: 0,
            failures: 0,
        });
    }

    fn prompt_delete(&mut self, targets: Vec<DeleteTarget>) {
        if targets.is_empty() {
            return;
        }
        let cursor = if self.delete_mode == DeleteMode::Parallel {
            1
        } else {
            0
        };
        if !matches!(self.mode, Mode::Loading(_)) {
            self.return_mode = Mode::Artifacts;
        }
        self.mode = Mode::DeleteModePick { targets, cursor };
    }

    fn begin_delete(&mut self, targets: Vec<DeleteTarget>) {
        if targets.is_empty() {
            return;
        }
        let total = targets.len();
        let first = targets[0].path.display().to_string();
        let mode = self.delete_mode;
        let (tx, rx) = mpsc::channel();
        cleaner::spawn_delete(targets, mode, tx);
        self.job = Some(Job::Delete {
            rx,
            started: Instant::now(),
        });
        self.start_loading(LoadingView {
            kind: LoadingKind::Deleting,
            title: format!("Deleting… ({})", mode.as_str()),
            detail: format!("0/{total}  starting — {first}"),
            progress: Some((0, total)),
            freed: 0,
            failures: 0,
        });
    }

    fn poll_job(&mut self) -> Result<()> {
        let Some(job) = self.job.take() else {
            return Ok(());
        };

        match job {
            Job::Scan {
                rx,
                roots,
                rescanning,
            } => match rx.try_recv() {
                Ok(Ok(report)) => {
                    self.apply_scan_results(roots, report, rescanning);
                }
                Ok(Err(err)) => {
                    self.job = None;
                    self.mode = self.return_mode.clone();
                    self.status =
                        Some((Style::default().fg(DANGER), format!("Scan failed: {err}")));
                }
                Err(TryRecvError::Empty) => {
                    if let Mode::Loading(view) = &mut self.mode {
                        view.detail = format!(
                            "Walking {}… [{}]",
                            join_roots(&roots),
                            self.scan_mode.as_str()
                        );
                    }
                    self.job = Some(Job::Scan {
                        rx,
                        roots,
                        rescanning,
                    });
                }
                Err(TryRecvError::Disconnected) => {
                    self.job = None;
                    self.mode = self.return_mode.clone();
                    self.status = Some((
                        Style::default().fg(DANGER),
                        "Scan thread ended unexpectedly.".into(),
                    ));
                }
            },
            Job::Delete { rx, started } => {
                let mut keep = true;
                loop {
                    match rx.try_recv() {
                        Ok(DeleteProgress::Started { total, mode }) => {
                            if let Mode::Loading(view) = &mut self.mode {
                                view.title = format!("Deleting… ({})", mode.as_str());
                                view.detail = format!("0/{total}  working…");
                                view.progress = Some((0, total));
                            }
                        }
                        Ok(DeleteProgress::ItemDone {
                            outcome,
                            completed,
                            total,
                            freed,
                            failed,
                            current,
                        }) => {
                            if outcome.ok() {
                                scanner::invalidate_cached_path(&outcome.path);
                                self.items.retain(|item| item.artifact.path != outcome.path);
                            }
                            if let Mode::Loading(view) = &mut self.mode {
                                let elapsed = scanner::format_duration(started.elapsed());
                                view.detail =
                                    format!("{completed}/{total}  {current}  ·  {elapsed}");
                                view.progress = Some((completed, total));
                                view.freed = freed;
                                view.failures = failed;
                            }
                        }
                        Ok(DeleteProgress::Finished {
                            ok,
                            failed,
                            freed,
                            elapsed,
                            last_error,
                            mode,
                        }) => {
                            self.finish_delete(ok, failed, freed, last_error, elapsed, mode);
                            keep = false;
                            break;
                        }
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            self.job = None;
                            self.mode = Mode::Artifacts;
                            self.status = Some((
                                Style::default().fg(DANGER),
                                "Delete worker ended unexpectedly.".into(),
                            ));
                            keep = false;
                            break;
                        }
                    }
                }
                if keep {
                    if let Mode::Loading(view) = &mut self.mode {
                        let _ = view;
                    }
                    self.job = Some(Job::Delete { rx, started });
                }
            }
        }
        Ok(())
    }

    fn apply_scan_results(
        &mut self,
        roots: Vec<PathBuf>,
        report: ScanReport,
        preserve_selection: bool,
    ) {
        let previously_selected: HashSet<PathBuf> = if preserve_selection {
            self.items
                .iter()
                .filter(|i| i.selected)
                .map(|i| i.artifact.path.clone())
                .collect()
        } else {
            HashSet::new()
        };

        let duration = report.duration;
        let mode = report.mode;
        let cache_hits = report.cache_hits;
        let cache_misses = report.cache_misses;
        self.last_scan = Some((duration, mode, cache_hits, cache_misses));
        self.roots = roots;
        self.items = report
            .matches
            .into_iter()
            .map(|artifact| {
                let selected = previously_selected.contains(&artifact.path);
                RowItem { artifact, selected }
            })
            .collect();
        let timing = scanner::format_duration(duration);
        if self.items.is_empty() {
            self.table_state.select(None);
            self.status = Some((
                Style::default().fg(WARN),
                format!("No artifacts found in {timing} [{mode}]. Try age=ALL or another folder."),
            ));
        } else {
            self.table_state.select(Some(0));
            let total: u64 = self.items.iter().map(|i| i.artifact.size_bytes).sum();
            self.status = Some((
                Style::default().fg(OK),
                format!(
                    "Found {} — {} in {timing} [{mode}]  (cache {}/{} hit)",
                    self.items.len(),
                    format_bytes(total),
                    cache_hits,
                    cache_hits + cache_misses
                ),
            ));
        }
        self.job = None;
        self.mode = Mode::Artifacts;
    }

    fn finish_delete(
        &mut self,
        ok: usize,
        failed: usize,
        freed: u64,
        last_error: Option<String>,
        elapsed: Duration,
        mode: DeleteMode,
    ) {
        self.job = None;
        let tree_len = self.build_tree().len();
        if tree_len == 0 {
            self.table_state.select(None);
        } else if let Some(i) = self.table_state.selected() {
            self.table_state.select(Some(i.min(tree_len - 1)));
        }

        let timing = scanner::format_duration(elapsed);
        self.mode = Mode::Artifacts;
        if failed == 0 {
            self.status = Some((
                Style::default().fg(OK),
                format!(
                    "Deleted {ok} items ({}) in {timing} [{mode}]",
                    format_bytes(freed)
                ),
            ));
        } else {
            self.status = Some((
                Style::default().fg(DANGER),
                format!(
                    "Freed {} in {timing} [{mode}]; {ok} ok, {failed} failed. {}",
                    format_bytes(freed),
                    last_error.unwrap_or_default()
                ),
            ));
        }
    }

    fn persist_config(&self) {
        let cfg = AppConfig {
            scan_mode: self.scan_mode,
            delete_mode: self.delete_mode,
            size_cache: self.use_cache,
        };
        let _ = config::save_config(&cfg);
    }

    fn handle_key(&mut self, code: KeyCode) -> Result<bool> {
        if matches!(code, KeyCode::Char('P') | KeyCode::F(12)) {
            self.pending_screenshot = true;
            return Ok(false);
        }
        match self.mode.clone() {
            Mode::Hub => self.handle_hub_key(code),
            Mode::Help => {
                if matches!(
                    code,
                    KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter | KeyCode::Char('?')
                ) {
                    self.mode = Mode::Hub;
                }
                Ok(false)
            }
            Mode::Picker => self.handle_picker_key(code),
            Mode::ScanModePick {
                roots,
                rescanning,
                cursor,
            } => self.handle_scan_mode_pick(code, roots, rescanning, cursor),
            Mode::DeleteModePick { targets, cursor } => {
                self.handle_delete_mode_pick(code, targets, cursor)
            }
            Mode::WholePcConfirm => self.handle_whole_pc_confirm(code),
            Mode::Artifacts => self.handle_artifacts_key(code),
            Mode::Confirm { scroll } => self.handle_confirm_key(code, scroll),
            Mode::Loading(_) => Ok(false),
        }
    }

    fn handle_whole_pc_confirm(&mut self, code: KeyCode) -> Result<bool> {
        match code {
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
                self.mode = Mode::Hub;
                self.status = Some((
                    Style::default().fg(MUTED),
                    "Whole-PC scan cancelled.".into(),
                ));
            }
            KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                let roots = list_system_roots();
                if roots.is_empty() {
                    self.mode = Mode::Hub;
                    self.status = Some((
                        Style::default().fg(DANGER),
                        "No system roots found to scan.".into(),
                    ));
                } else {
                    self.prompt_scan(roots, false);
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_delete_mode_pick(
        &mut self,
        code: KeyCode,
        targets: Vec<DeleteTarget>,
        cursor: usize,
    ) -> Result<bool> {
        match code {
            KeyCode::Esc => {
                self.mode = Mode::Artifacts;
                self.status = Some((
                    Style::default().fg(MUTED),
                    "Delete cancelled — selection kept.".into(),
                ));
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.mode = Mode::DeleteModePick { targets, cursor: 0 };
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.mode = Mode::DeleteModePick { targets, cursor: 1 };
            }
            KeyCode::Char('1') | KeyCode::Char('s') => {
                self.delete_mode = DeleteMode::Single;
                self.persist_config();
                self.begin_delete(targets);
            }
            KeyCode::Char('2') | KeyCode::Char('p') => {
                self.delete_mode = DeleteMode::Parallel;
                self.persist_config();
                self.begin_delete(targets);
            }
            KeyCode::Enter => {
                self.delete_mode = if cursor == 0 {
                    DeleteMode::Single
                } else {
                    DeleteMode::Parallel
                };
                self.persist_config();
                self.begin_delete(targets);
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_scan_mode_pick(
        &mut self,
        code: KeyCode,
        roots: Vec<PathBuf>,
        rescanning: bool,
        cursor: usize,
    ) -> Result<bool> {
        match code {
            KeyCode::Esc => {
                self.mode = self.return_mode.clone();
                self.status = Some((
                    Style::default().fg(MUTED),
                    "Scan cancelled — folders stay queued.".into(),
                ));
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.mode = Mode::ScanModePick {
                    roots,
                    rescanning,
                    cursor: 0,
                };
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.mode = Mode::ScanModePick {
                    roots,
                    rescanning,
                    cursor: 1,
                };
            }
            KeyCode::Char('1') | KeyCode::Char('s') => {
                self.apply_scan_mode_and_start(ScanMode::Single, roots, rescanning);
            }
            KeyCode::Char('2') | KeyCode::Char('p') => {
                self.apply_scan_mode_and_start(ScanMode::Parallel, roots, rescanning);
            }
            KeyCode::Enter => {
                let mode = if cursor == 0 {
                    ScanMode::Single
                } else {
                    ScanMode::Parallel
                };
                self.apply_scan_mode_and_start(mode, roots, rescanning);
            }
            _ => {}
        }
        Ok(false)
    }

    fn apply_scan_mode_and_start(&mut self, mode: ScanMode, roots: Vec<PathBuf>, rescanning: bool) {
        self.scan_mode = mode;
        self.persist_config();
        self.begin_scan(roots, rescanning);
    }

    /// Promote picker marks into the hub queue and focus “Scan queued”.
    fn return_to_hub_from_picker(&mut self) {
        let mut added = 0usize;
        for path in self.picker.marked.iter() {
            if !self.queued_roots.iter().any(|q| q == path) {
                self.queued_roots.push(path.clone());
                added += 1;
            }
        }
        self.mode = Mode::Hub;
        if self.queued_roots.is_empty() {
            self.status = Some((
                Style::default().fg(MUTED),
                "Back at hub. Mark folders with Space, then s to scan or a to queue.".into(),
            ));
        } else {
            self.hub_state.select(Some(2));
            self.status = Some((
                Style::default().fg(OK),
                if added > 0 {
                    format!(
                        "Queued {} folder(s) ({} total). Enter to choose scan mode.",
                        added,
                        self.queued_roots.len()
                    )
                } else {
                    format!(
                        "{} folder(s) ready — Enter on “Scan queued” to pick a mode.",
                        self.queued_roots.len()
                    )
                },
            ));
        }
    }

    fn handle_hub_key(&mut self, code: KeyCode) -> Result<bool> {
        match code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc => return Ok(true),
            KeyCode::Down | KeyCode::Char('j') => self.move_hub(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_hub(-1),
            KeyCode::Char('b') | KeyCode::Char('o') => {
                self.mode = Mode::Picker;
                self.status = Some((
                    Style::default().fg(MUTED),
                    "Navigate with ↑/↓ — Enter opens, Space marks, s scans.".into(),
                ));
            }
            KeyCode::Char('?') | KeyCode::Char('h') => self.mode = Mode::Help,
            KeyCode::Char('p') => self.cycle_scan_mode(),
            KeyCode::Char('D') => self.cycle_delete_mode(),
            KeyCode::Enter => {
                let idx = self.hub_state.selected().unwrap_or(0);
                if let Some(action) = HubAction::ALL.get(idx).copied() {
                    return self.run_hub_action(action);
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn cycle_scan_mode(&mut self) {
        self.scan_mode = self.scan_mode.cycle();
        self.persist_config();
        self.status = Some((
            if self.scan_mode == ScanMode::Parallel {
                Style::default().fg(WARN)
            } else {
                Style::default().fg(OK)
            },
            match self.scan_mode {
                ScanMode::Parallel => {
                    "Scan mode → parallel (faster; may spike CPU/disk I/O). Saved.".into()
                }
                ScanMode::Single => {
                    "Scan mode → single (safer on low-core / busy machines). Saved.".into()
                }
            },
        ));
    }

    fn cycle_delete_mode(&mut self) {
        self.delete_mode = self.delete_mode.cycle();
        self.persist_config();
        self.status = Some((
            if self.delete_mode == DeleteMode::Parallel {
                Style::default().fg(WARN)
            } else {
                Style::default().fg(OK)
            },
            match self.delete_mode {
                DeleteMode::Parallel => {
                    "Delete mode → parallel (faster; heavier disk I/O & AV). Saved.".into()
                }
                DeleteMode::Single => {
                    "Delete mode → single (safer on low-core / busy machines). Saved.".into()
                }
            },
        ));
    }

    fn run_hub_action(&mut self, action: HubAction) -> Result<bool> {
        match action {
            HubAction::BrowseFolders => self.mode = Mode::Picker,
            HubAction::ScanCwd => {
                let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                self.prompt_scan(vec![cwd], false);
            }
            HubAction::ScanQueued => {
                if self.queued_roots.is_empty() {
                    self.status = Some((
                        Style::default().fg(WARN),
                        "Nothing queued yet — press b to browse and mark folders.".into(),
                    ));
                } else {
                    self.prompt_scan(self.queued_roots.clone(), false);
                }
            }
            HubAction::ScanWholePc => {
                let roots = list_system_roots();
                if roots.is_empty() {
                    self.status = Some((
                        Style::default().fg(DANGER),
                        "No system roots found to scan.".into(),
                    ));
                } else {
                    self.mode = Mode::WholePcConfirm;
                }
            }
            HubAction::CycleScanMode => self.cycle_scan_mode(),
            HubAction::CycleDeleteMode => self.cycle_delete_mode(),
            HubAction::ToggleAll => {
                self.include_all = !self.include_all;
                self.status = Some((
                    Style::default().fg(OK),
                    if self.include_all {
                        "Including recently modified projects.".into()
                    } else {
                        format!("Only artifacts older than {} day(s).", self.min_days)
                    },
                ));
            }
            HubAction::MinDaysDown => {
                self.include_all = false;
                self.min_days = self.min_days.saturating_sub(1);
                self.status = Some((
                    Style::default().fg(MUTED),
                    format!("min-days → {}", self.min_days),
                ));
            }
            HubAction::MinDaysUp => {
                self.include_all = false;
                self.min_days = self.min_days.saturating_add(1);
                self.status = Some((
                    Style::default().fg(MUTED),
                    format!("min-days → {}", self.min_days),
                ));
            }
            HubAction::ShowHelp => self.mode = Mode::Help,
            HubAction::Quit => return Ok(true),
        }
        Ok(false)
    }

    fn handle_picker_key(&mut self, code: KeyCode) -> Result<bool> {
        if self.picker.filter_focused {
            match code {
                KeyCode::Esc => self.picker.filter_focused = false,
                KeyCode::Enter => {
                    self.picker.filter_focused = false;
                    self.picker.apply_filter_keep_selection();
                }
                KeyCode::Backspace => {
                    self.picker.filter.pop();
                    self.picker.apply_filter_keep_selection();
                }
                KeyCode::Char(c) => {
                    self.picker.filter.push(c);
                    self.picker.apply_filter_keep_selection();
                }
                _ => {}
            }
            return Ok(false);
        }

        match code {
            KeyCode::Esc => self.return_to_hub_from_picker(),
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Down | KeyCode::Char('j') => self.picker.move_sel(1),
            KeyCode::Up | KeyCode::Char('k') => self.picker.move_sel(-1),
            KeyCode::Backspace | KeyCode::Char('u') => self.picker.go_up(),
            KeyCode::Char('/') | KeyCode::Char('f') => self.picker.filter_focused = true,
            KeyCode::Char(' ') => self.picker.toggle_mark_selected(),
            KeyCode::Char('c') => {
                self.picker = FolderPicker::open_computer();
            }
            KeyCode::Char('h') => {
                if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
                    self.picker = FolderPicker::open(PathBuf::from(home));
                }
            }
            KeyCode::Char('m') => {
                self.picker.mark_cwd();
                if let Some(cwd) = &self.picker.cwd {
                    self.status =
                        Some((Style::default().fg(OK), format!("Marked {}", cwd.display())));
                }
            }
            KeyCode::Enter => self.picker.enter_selected(),
            KeyCode::Char('s') => {
                let mut roots: Vec<PathBuf> = self.picker.marked.iter().cloned().collect();
                if roots.is_empty() {
                    if let Some(cwd) = self.picker.cwd.clone() {
                        roots.push(cwd);
                    } else if let Some(sel) = self.picker.selected_path() {
                        roots.push(sel);
                    }
                }
                if roots.is_empty() {
                    self.status = Some((
                        Style::default().fg(WARN),
                        "Open a drive/folder first, then press s.".into(),
                    ));
                } else {
                    roots.sort();
                    roots.dedup();
                    self.queued_roots = roots.clone();
                    self.prompt_scan(roots, false);
                }
            }
            KeyCode::Char('a') => {
                let mut roots: Vec<PathBuf> = self.picker.marked.iter().cloned().collect();
                if roots.is_empty() {
                    if let Some(cwd) = &self.picker.cwd {
                        roots.push(cwd.clone());
                    }
                }
                if roots.is_empty() {
                    self.status = Some((
                        Style::default().fg(WARN),
                        "Mark folders with Space, or m to mark the current folder.".into(),
                    ));
                } else {
                    for r in roots {
                        if !self.queued_roots.iter().any(|q| q == &r) {
                            self.queued_roots.push(r);
                        }
                    }
                    self.return_to_hub_from_picker();
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_artifacts_key(&mut self, code: KeyCode) -> Result<bool> {
        match code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc | KeyCode::Char('b') => {
                self.mode = Mode::Hub;
                self.status = Some((
                    Style::default().fg(MUTED),
                    "Back at hub — scan results are still in memory.".into(),
                ));
            }
            KeyCode::Char('o') => self.mode = Mode::Picker,
            KeyCode::Down | KeyCode::Char('j') => self.move_artifact_sel(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_artifact_sel(-1),
            KeyCode::Char(' ') => self.toggle_selected(),
            KeyCode::Char('h') | KeyCode::Left | KeyCode::Right => {
                self.toggle_collapse_at_cursor();
            }
            KeyCode::Enter => {
                if self.cursor_on_project() {
                    self.toggle_collapse_at_cursor();
                } else {
                    self.request_delete();
                }
            }
            KeyCode::Char('a') => self.set_all_selected(true),
            KeyCode::Char('n') => self.set_all_selected(false),
            KeyCode::Char('s') => {
                self.sort = self.sort.next();
                self.status = Some((
                    Style::default().fg(MUTED),
                    format!("Sorted by {} (projects grouped)", self.sort.label()),
                ));
                let len = self.build_tree().len();
                if len == 0 {
                    self.table_state.select(None);
                } else if let Some(i) = self.table_state.selected() {
                    self.table_state.select(Some(i.min(len - 1)));
                }
            }
            KeyCode::Char('r') => {
                if self.roots.is_empty() {
                    self.status = Some((
                        Style::default().fg(WARN),
                        "Nothing to rescan — pick folders first.".into(),
                    ));
                } else {
                    self.prompt_scan(self.roots.clone(), true);
                }
            }
            KeyCode::Char('d') => self.request_delete(),
            KeyCode::Char('?') => self.mode = Mode::Help,
            _ => {}
        }
        Ok(false)
    }

    fn handle_confirm_key(&mut self, code: KeyCode, scroll: usize) -> Result<bool> {
        match code {
            KeyCode::Char('n') | KeyCode::Esc => self.mode = Mode::Artifacts,
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Down | KeyCode::Char('j') => {
                let max = self.selected_count().saturating_sub(1);
                self.mode = Mode::Confirm {
                    scroll: (scroll + 1).min(max),
                };
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.mode = Mode::Confirm {
                    scroll: scroll.saturating_sub(1),
                };
            }
            KeyCode::Char('y') | KeyCode::Enter => {
                let targets = self.selected_targets();
                self.prompt_delete(targets);
            }
            _ => {}
        }
        Ok(false)
    }

    fn move_hub(&mut self, delta: isize) {
        let len = HubAction::ALL.len() as isize;
        let cur = self.hub_state.selected().unwrap_or(0) as isize;
        self.hub_state
            .select(Some((cur + delta).rem_euclid(len) as usize));
    }

    fn move_artifact_sel(&mut self, delta: isize) {
        let len = self.build_tree().len() as isize;
        if len == 0 {
            self.table_state.select(None);
            return;
        }
        let current = self.table_state.selected().unwrap_or(0) as isize;
        self.table_state
            .select(Some((current + delta).rem_euclid(len) as usize));
    }

    fn toggle_selected(&mut self) {
        let rows = self.build_tree();
        let Some(i) = self.table_state.selected() else {
            return;
        };
        let Some(row) = rows.get(i) else {
            return;
        };
        match row {
            TreeRow::Project { child_indices, .. } => {
                let all_on = child_indices
                    .iter()
                    .all(|&idx| self.items.get(idx).is_some_and(|it| it.selected));
                let next = !all_on;
                for &idx in child_indices {
                    if let Some(item) = self.items.get_mut(idx) {
                        item.selected = next;
                    }
                }
                self.status = Some((
                    Style::default().fg(MUTED),
                    if next {
                        format!("Selected {} artifact(s) in project.", child_indices.len())
                    } else {
                        "Cleared project selection.".into()
                    },
                ));
            }
            TreeRow::Artifact { item_index, .. } => {
                if let Some(item) = self.items.get_mut(*item_index) {
                    item.selected = !item.selected;
                }
            }
        }
    }

    fn cursor_on_project(&self) -> bool {
        let rows = self.build_tree();
        self.table_state
            .selected()
            .and_then(|i| rows.get(i))
            .is_some_and(|r| matches!(r, TreeRow::Project { .. }))
    }

    fn request_delete(&mut self) {
        if self.selected_count() == 0 {
            self.status = Some((
                Style::default().fg(WARN),
                "Space-select at least one artifact first.".into(),
            ));
        } else {
            self.mode = Mode::Confirm { scroll: 0 };
        }
    }

    fn toggle_collapse_at_cursor(&mut self) {
        let rows = self.build_tree();
        let Some(i) = self.table_state.selected() else {
            return;
        };
        let Some(TreeRow::Project {
            path, collapsed, ..
        }) = rows.get(i)
        else {
            return;
        };
        if *collapsed {
            self.collapsed.remove(path);
        } else {
            self.collapsed.insert(path.clone());
        }
    }

    /// Group artifacts under their parent project folder for the tree table.
    fn build_tree(&self) -> Vec<TreeRow> {
        let mut groups: HashMap<PathBuf, Vec<usize>> = HashMap::new();
        for (i, item) in self.items.iter().enumerate() {
            let project = item
                .artifact
                .path
                .parent()
                .unwrap_or(item.artifact.path.as_path())
                .to_path_buf();
            groups.entry(project).or_default().push(i);
        }

        let mut projects: Vec<(PathBuf, Vec<usize>, u64)> = groups
            .into_iter()
            .map(|(path, idxs)| {
                let total = idxs
                    .iter()
                    .map(|&i| self.items[i].artifact.size_bytes)
                    .sum();
                (path, idxs, total)
            })
            .collect();

        match self.sort {
            SortMode::Size => projects.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0))),
            SortMode::Age => projects.sort_by(|a, b| {
                let age_a =
                    a.1.iter()
                        .map(|&i| self.items[i].artifact.age_days)
                        .max()
                        .unwrap_or(0);
                let age_b =
                    b.1.iter()
                        .map(|&i| self.items[i].artifact.age_days)
                        .max()
                        .unwrap_or(0);
                age_b.cmp(&age_a).then(a.0.cmp(&b.0))
            }),
            SortMode::Path => projects.sort_by(|a, b| a.0.cmp(&b.0)),
        }

        for (_, idxs, _) in &mut projects {
            match self.sort {
                SortMode::Size => idxs.sort_by(|&a, &b| {
                    self.items[b]
                        .artifact
                        .size_bytes
                        .cmp(&self.items[a].artifact.size_bytes)
                        .then(
                            self.items[a]
                                .artifact
                                .kind
                                .as_str()
                                .cmp(self.items[b].artifact.kind.as_str()),
                        )
                }),
                SortMode::Age => idxs.sort_by(|&a, &b| {
                    self.items[b]
                        .artifact
                        .age_days
                        .cmp(&self.items[a].artifact.age_days)
                        .then(
                            self.items[a]
                                .artifact
                                .kind
                                .as_str()
                                .cmp(self.items[b].artifact.kind.as_str()),
                        )
                }),
                SortMode::Path => idxs.sort_by(|&a, &b| {
                    self.items[a]
                        .artifact
                        .kind
                        .as_str()
                        .cmp(self.items[b].artifact.kind.as_str())
                }),
            }
        }

        let mut rows = Vec::new();
        for (path, child_indices, total_bytes) in projects {
            let collapsed = self.collapsed.contains(&path);
            let label = project_label(&path, &self.roots);
            rows.push(TreeRow::Project {
                path,
                label,
                total_bytes,
                child_indices: child_indices.clone(),
                collapsed,
            });
            if !collapsed {
                let last = child_indices.len().saturating_sub(1);
                for (ci, idx) in child_indices.into_iter().enumerate() {
                    rows.push(TreeRow::Artifact {
                        item_index: idx,
                        is_last: ci == last,
                    });
                }
            }
        }
        rows
    }

    fn set_all_selected(&mut self, value: bool) {
        for item in &mut self.items {
            item.selected = value;
        }
        self.status = Some((
            Style::default().fg(MUTED),
            if value {
                format!("Selected all {} artifact(s).", self.items.len())
            } else {
                "Cleared selection.".into()
            },
        ));
    }

    fn selected_count(&self) -> usize {
        self.items.iter().filter(|i| i.selected).count()
    }

    fn selected_bytes(&self) -> u64 {
        self.items
            .iter()
            .filter(|i| i.selected)
            .map(|i| i.artifact.size_bytes)
            .sum()
    }

    fn selected_targets(&self) -> Vec<DeleteTarget> {
        self.items
            .iter()
            .filter(|i| i.selected)
            .map(|i| DeleteTarget {
                path: i.artifact.path.clone(),
                known_bytes: Some(i.artifact.size_bytes),
            })
            .collect()
    }

    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(Style::default().bg(BG)), area);

        match self.mode.clone() {
            Mode::Hub => self.render_hub(frame, area),
            Mode::Help => {
                self.render_hub(frame, area);
                self.render_help(frame, area);
            }
            Mode::Picker => self.render_picker(frame, area),
            Mode::ScanModePick { roots, cursor, .. } => {
                match self.return_mode {
                    Mode::Picker => self.render_picker(frame, area),
                    Mode::Artifacts => self.render_artifacts(frame, area),
                    _ => self.render_hub(frame, area),
                }
                self.render_scan_mode_pick(frame, area, &roots, cursor);
            }
            Mode::DeleteModePick { targets, cursor } => {
                self.render_artifacts(frame, area);
                self.render_delete_mode_pick(frame, area, &targets, cursor);
            }
            Mode::WholePcConfirm => {
                self.render_hub(frame, area);
                self.render_whole_pc_confirm(frame, area);
            }
            Mode::Artifacts => self.render_artifacts(frame, area),
            Mode::Confirm { scroll } => {
                self.render_artifacts(frame, area);
                self.render_confirm_modal(frame, area, scroll);
            }
            Mode::Loading(view) => {
                match self.return_mode {
                    Mode::Picker => self.render_picker(frame, area),
                    Mode::Artifacts | Mode::Confirm { .. } => self.render_artifacts(frame, area),
                    _ => self.render_hub(frame, area),
                }
                self.render_loading(frame, area, &view);
            }
        }
    }

    fn render_hub(&mut self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::vertical([
            Constraint::Length(8),
            Constraint::Min(8),
            Constraint::Length(7),
            Constraint::Length(3),
        ])
        .areas::<4>(area);

        let filter = if self.include_all {
            "all ages".into()
        } else {
            format!("{}d+", self.min_days)
        };
        let mode_style = if self.scan_mode == ScanMode::Parallel {
            Style::default().fg(WARN)
        } else {
            Style::default().fg(OK)
        };

        let title = Paragraph::new(vec![
            Line::from(vec![
                Span::styled(
                    "devsweep",
                    Style::default()
                        .fg(ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  •  by ADPMC",
                    Style::default().fg(MUTED),
                ),
            ]),
            Line::from(Span::styled(
                "Clean node_modules, target, .next, and other heavy build caches",
                Style::default().fg(TEXT),
            )),
            Line::from(vec![
                Span::styled("scan ", Style::default().fg(MUTED)),
                Span::styled(self.scan_mode.as_str(), mode_style),
                Span::raw("   "),
                Span::styled("delete ", Style::default().fg(MUTED)),
                Span::styled(
                    self.delete_mode.as_str(),
                    if self.delete_mode == DeleteMode::Parallel {
                        Style::default().fg(WARN)
                    } else {
                        Style::default().fg(OK)
                    },
                ),
                Span::raw("   "),
                Span::styled("filter ", Style::default().fg(MUTED)),
                Span::styled(filter, Style::default().fg(TEXT)),
                Span::raw("   "),
                Span::styled("queued ", Style::default().fg(MUTED)),
                Span::styled(
                    self.queued_roots.len().to_string(),
                    Style::default().fg(ACCENT),
                ),
            ]),
            Line::from(Span::styled(
                self.status
                    .as_ref()
                    .map(|(_, m)| m.as_str())
                    .unwrap_or(""),
                self.status
                    .as_ref()
                    .map(|(s, _)| *s)
                    .unwrap_or_else(|| Style::default().fg(MUTED)),
            )),
            if self.delete_mode == DeleteMode::Parallel {
                Line::from(Span::styled(
                    "⚠ Parallel delete increases disk I/O & antivirus load — prefer Single on low-core PCs.",
                    Style::default().fg(WARN),
                ))
            } else if self.scan_mode == ScanMode::Parallel {
                Line::from(Span::styled(
                    "⚠ Parallel scan can spike CPU/disk I/O — prefer Single on low-core machines.",
                    Style::default().fg(WARN),
                ))
            } else {
                Line::from(Span::styled(
                    "Arwindpianist Multimedia & Consulting  ·  arwin@arwindpianist.com",
                    Style::default().fg(MUTED),
                ))
            },
        ])
        .block(panel(" Home "));
        frame.render_widget(title, chunks[0]);

        let items: Vec<ListItem> = HubAction::ALL
            .iter()
            .map(|action| {
                let style = match action {
                    HubAction::BrowseFolders => {
                        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
                    }
                    HubAction::ScanWholePc => Style::default().fg(WARN),
                    HubAction::Quit => Style::default().fg(MUTED),
                    _ => Style::default().fg(TEXT),
                };
                ListItem::new(Line::from(Span::styled(action.label(self), style)))
            })
            .collect();

        let list = List::new(items)
            .block(panel(" What do you want to do? "))
            .highlight_style(
                Style::default()
                    .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
                    .fg(ACCENT)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("");
        frame.render_stateful_widget(list, chunks[1], &mut self.hub_state);

        let queued_line = if self.queued_roots.is_empty() {
            "  No folders queued yet.".to_string()
        } else {
            let preview = self
                .queued_roots
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join("  ·  ");
            format!(
                "  {} ready: {}",
                self.queued_roots.len(),
                truncate(&preview, 70)
            )
        };
        let tips = Paragraph::new(vec![
            Line::from(Span::styled(
                "Queued folders",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(queued_line, Style::default().fg(TEXT))),
            Line::from(Span::styled(
                "  Mark in browser (Space) → Esc/a returns here with “Scan queued” selected",
                Style::default().fg(MUTED),
            )),
            Line::from(Span::styled(
                "  Press s (or Enter on Scan) → choose Single or Parallel before scanning",
                Style::default().fg(MUTED),
            )),
            Line::from(Span::styled(
                "  “Scan entire PC” asks for confirmation — full drive walks are slow/heavy",
                Style::default().fg(WARN),
            )),
        ])
        .block(panel(" Tips "));
        frame.render_widget(tips, chunks[2]);

        frame.render_widget(
            footer_bar(
                " ↑/↓ Move  •  Enter Select  •  b Browse  •  p Scan  •  D Delete  •  P/F12 Shot  •  q Quit ",
            ),
            chunks[3],
        );
    }

    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let popup = centered_rect(area, 82, 82);
        frame.render_widget(Clear, popup);
        let body = Paragraph::new(vec![
            Line::from(Span::styled(
                "Keyboard",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from("  Hub      ↑/↓  Enter  b browse  p scan-mode  D delete-mode"),
            Line::from("  Browser  Enter open  Space mark  s scan  a queue  Esc hub"),
            Line::from("  Scan     choose Single (1) or Parallel (2) before every scan"),
            Line::from("  Whole PC confirm warning first — walks every drive (slow/heavy)"),
            Line::from("  Results  tree by project  •  Enter collapse  •  Space toggle"),
            Line::from("           a/n all/none  s sort  r rescan  d delete  Esc hub"),
            Line::from("  Delete   y confirm → choose Single/Parallel → live progress"),
            Line::from("  Shot     P or F12 saves PNG to assets/screenshots/"),
            Line::from(""),
            Line::from(Span::styled(
                "Modes",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from("  scan single     sequential walkdir (safer)"),
            Line::from("  scan parallel   jwalk + rayon (faster; heavier I/O)"),
            Line::from("  delete single   one folder at a time (safer)"),
            Line::from("  delete parallel concurrent removals (faster; heavier I/O + AV)"),
            Line::from(""),
            Line::from(Span::styled(
                "CLI (optional)",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from("  --scan-mode single|parallel  --delete-mode single|parallel"),
            Line::from("  --no-cache  --all  --min-days N  --dry-run  --json  --yes"),
            Line::from("  --demo-screenshots  export marketing PNGs"),
            Line::from(""),
            Line::from(Span::styled(
                "Arwindpianist Multimedia & Consulting (ADPMC)",
                Style::default().fg(MUTED),
            )),
            Line::from(Span::styled(
                "arwin@arwindpianist.com  ·  https://devsweep.arwindpianist.com",
                Style::default().fg(MUTED),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Esc / Enter / ?  closes this panel",
                Style::default().fg(MUTED),
            )),
        ])
        .style(Style::default().fg(TEXT))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(ACCENT))
                .style(Style::default().bg(PANEL))
                .title(Span::styled(" Help ", Style::default().fg(ACCENT))),
        );
        frame.render_widget(body, popup);
    }

    fn render_picker(&mut self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::vertical([
            Constraint::Length(4),
            Constraint::Min(5),
            Constraint::Length(4),
            Constraint::Length(3),
        ])
        .areas::<4>(area);

        let location = match &self.picker.cwd {
            None => "This PC (system roots)".to_string(),
            Some(p) => p.display().to_string(),
        };
        let filter_style = if self.picker.filter_focused {
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(MUTED)
        };
        let filter_text = if self.picker.filter.is_empty() {
            if self.picker.filter_focused {
                "▌".into()
            } else {
                "press / to search folder names".into()
            }
        } else if self.picker.filter_focused {
            format!("{}▌", self.picker.filter)
        } else {
            self.picker.filter.clone()
        };

        frame.render_widget(
            Paragraph::new(vec![
                Line::from(vec![
                    Span::styled("here    ", Style::default().fg(MUTED)),
                    Span::styled(truncate(&location, 90), Style::default().fg(TEXT)),
                ]),
                Line::from(vec![
                    Span::styled("filter  ", Style::default().fg(MUTED)),
                    Span::styled(filter_text, filter_style),
                    Span::raw("   "),
                    Span::styled("marked ", Style::default().fg(MUTED)),
                    Span::styled(
                        self.picker.marked.len().to_string(),
                        Style::default().fg(ACCENT),
                    ),
                ]),
            ])
            .block(panel(" Folder browser ")),
            chunks[0],
        );

        let visible = self.picker.visible();
        let items: Vec<ListItem> = if visible.is_empty() {
            vec![ListItem::new(Line::from(Span::styled(
                "  (no folders here — Backspace to go up, c for system roots)",
                Style::default().fg(MUTED),
            )))]
        } else {
            visible
                .iter()
                .map(|path| {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    let marked = self.picker.marked.contains(*path);
                    let prefix = if marked { "[x] " } else { "[ ] " };
                    let style = if marked {
                        Style::default().fg(ACCENT)
                    } else {
                        Style::default().fg(TEXT)
                    };
                    ListItem::new(Line::from(Span::styled(format!("{prefix}{name}/"), style)))
                })
                .collect()
        };

        let dir_title = format!(" Directories ({}) ", visible.len());
        let list = List::new(items)
            .block(panel(&dir_title))
            .highlight_style(
                Style::default()
                    .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
                    .fg(TEXT)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▸ ");
        frame.render_stateful_widget(list, chunks[1], &mut self.picker.list_state);

        let marked_preview = if self.picker.marked.is_empty() {
            "None yet — Space toggles a mark, m marks this folder, s scans.".into()
        } else {
            self.picker
                .marked
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join("  ·  ")
        };
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled("Marked", Style::default().fg(MUTED))),
                Line::from(Span::styled(
                    truncate(&marked_preview, chunks[2].width.saturating_sub(4) as usize),
                    Style::default().fg(TEXT),
                )),
            ])
            .block(panel("")),
            chunks[2],
        );

        frame.render_widget(
            footer_bar(
                " Enter Open  •  Space Mark  •  s Scan (pick mode)  •  a Queue  •  Esc Hub (keeps marks) ",
            ),
            chunks[3],
        );
    }

    fn render_artifacts(&mut self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::vertical([
            Constraint::Length(5),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .areas::<3>(area);

        self.render_header(frame, chunks[0]);
        if self.items.is_empty() {
            self.render_empty_artifacts(frame, chunks[1]);
        } else {
            self.render_table(frame, chunks[1]);
        }
        frame.render_widget(
            footer_bar(
                " ↑/↓  •  Space  •  Enter Collapse  •  a/n  •  s Sort  •  d Delete  •  P Shot  •  Esc Hub ",
            ),
            chunks[2],
        );
    }

    fn render_empty_artifacts(&self, frame: &mut Frame, area: Rect) {
        let msg = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No artifacts in this view",
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Try toggling the age filter to ALL, or press o to browse another folder.",
                Style::default().fg(MUTED),
            )),
            Line::from(Span::styled(
                "Esc returns to the hub.",
                Style::default().fg(MUTED),
            )),
        ])
        .alignment(Alignment::Center)
        .block(panel(" Artifacts "));
        frame.render_widget(msg, area);
    }

    fn render_header(&self, frame: &mut Frame, area: Rect) {
        let roots = if self.roots.is_empty() {
            "—".into()
        } else {
            join_roots(&self.roots)
        };
        let filter = if self.include_all {
            "all ages".to_string()
        } else {
            format!("min-days {}", self.min_days)
        };
        let total: u64 = self.items.iter().map(|i| i.artifact.size_bytes).sum();
        let selected = self.selected_bytes();
        let scan_bits = self
            .last_scan
            .map(|(d, mode, hits, misses)| {
                format!(
                    "scan {} [{}] cache {}/{}",
                    scanner::format_duration(d),
                    mode,
                    hits,
                    hits + misses
                )
            })
            .unwrap_or_else(|| format!("scan — [{}]", self.scan_mode));

        let block = panel(" devsweep • ADPMC ");
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let lines = vec![
            Line::from(vec![
                Span::styled("roots ", Style::default().fg(MUTED)),
                Span::styled(
                    truncate(&roots, inner.width.saturating_sub(7) as usize),
                    Style::default().fg(TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("filter ", Style::default().fg(MUTED)),
                Span::styled(filter, Style::default().fg(TEXT)),
                Span::raw("  "),
                Span::styled("sort ", Style::default().fg(MUTED)),
                Span::styled(self.sort.label(), Style::default().fg(ACCENT)),
                Span::raw("  "),
                Span::styled("total ", Style::default().fg(MUTED)),
                Span::styled(format_bytes(total), Style::default().fg(TEXT)),
                Span::raw("  "),
                Span::styled("selected ", Style::default().fg(MUTED)),
                Span::styled(
                    format_bytes(selected),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ),
                Span::raw("  "),
                Span::styled(scan_bits, Style::default().fg(MUTED)),
            ]),
            self.status
                .as_ref()
                .map(|(style, msg)| Line::from(Span::styled(msg.clone(), *style)))
                .unwrap_or_else(|| Line::from(Span::styled("Ready.", Style::default().fg(MUTED)))),
        ];
        frame.render_widget(Paragraph::new(lines), inner);
    }

    fn render_table(&mut self, frame: &mut Frame, area: Rect) {
        let tree = self.build_tree();
        let project_count = tree
            .iter()
            .filter(|r| matches!(r, TreeRow::Project { .. }))
            .count();

        let header = Row::new([
            Cell::from("Sel"),
            Cell::from("Project / artifact"),
            Cell::from("Age"),
            Cell::from("Size"),
        ])
        .style(Style::default().fg(MUTED).add_modifier(Modifier::BOLD))
        .height(1);

        let rows = tree.iter().map(|row| match row {
            TreeRow::Project {
                label,
                total_bytes,
                child_indices,
                collapsed,
                ..
            } => {
                let selected_n = child_indices
                    .iter()
                    .filter(|&&i| self.items.get(i).is_some_and(|it| it.selected))
                    .count();
                let check = if selected_n == 0 {
                    "[ ]"
                } else if selected_n == child_indices.len() {
                    "[x]"
                } else {
                    "[-]"
                };
                let check_style = if selected_n > 0 {
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(MUTED)
                };
                let marker = if *collapsed { "▶" } else { "▼" };
                let name = format!(
                    "{marker} {label}  ({} artifact{})",
                    child_indices.len(),
                    if child_indices.len() == 1 { "" } else { "s" }
                );
                Row::new([
                    Cell::from(Span::styled(check, check_style)),
                    Cell::from(Span::styled(
                        name,
                        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                    )),
                    Cell::from(Span::styled("—", Style::default().fg(MUTED))),
                    Cell::from(Span::styled(
                        format_bytes(*total_bytes),
                        Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
                    )),
                ])
                .height(1)
            }
            TreeRow::Artifact {
                item_index,
                is_last,
            } => {
                let item = &self.items[*item_index];
                let check = if item.selected { "[x]" } else { "[ ]" };
                let check_style = if item.selected {
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(MUTED)
                };
                let branch = if *is_last { "└─" } else { "├─" };
                let name = format!("  {branch} {}", item.artifact.kind.as_str());
                Row::new([
                    Cell::from(Span::styled(check, check_style)),
                    Cell::from(Span::styled(name, Style::default().fg(TEXT))),
                    Cell::from(Span::styled(
                        format!("{}d ago", item.artifact.age_days),
                        Style::default().fg(MUTED),
                    )),
                    Cell::from(Span::styled(
                        format_bytes(item.artifact.size_bytes),
                        Style::default().fg(TEXT),
                    )),
                ])
                .height(1)
            }
        });

        let table_title = format!(
            " Projects ({project_count}) · Artifacts ({}) ",
            self.items.len()
        );
        let table = Table::new(
            rows,
            [
                Constraint::Length(5),
                Constraint::Min(28),
                Constraint::Length(10),
                Constraint::Length(10),
            ],
        )
        .header(header)
        .block(panel(&table_title))
        .row_highlight_style(
            Style::default()
                .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
                .fg(TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(Span::styled("▸ ", Style::default().fg(ACCENT)))
        .highlight_spacing(HighlightSpacing::Always)
        .column_spacing(1);

        if tree.is_empty() {
            self.table_state.select(None);
        } else if let Some(i) = self.table_state.selected() {
            if i >= tree.len() {
                self.table_state.select(Some(tree.len() - 1));
            }
        } else {
            self.table_state.select(Some(0));
        }

        frame.render_stateful_widget(table, area, &mut self.table_state);
    }

    fn render_whole_pc_confirm(&self, frame: &mut Frame, area: Rect) {
        let popup = centered_rect(area, 74, 62);
        frame.render_widget(Clear, popup);

        let roots = list_system_roots();
        let roots_list = if roots.is_empty() {
            "(none found)".into()
        } else {
            join_roots(&roots)
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(WARN))
            .style(Style::default().bg(PANEL).fg(TEXT))
            .title(Span::styled(
                " Scan entire PC? ",
                Style::default().fg(WARN).add_modifier(Modifier::BOLD),
            ))
            .title_bottom(Span::styled(
                " y / Enter start  •  n / Esc cancel ",
                Style::default().fg(MUTED),
            ));
        let inner = block.inner(popup).inner(Margin::new(1, 0));
        frame.render_widget(block, popup);

        let body = Paragraph::new(vec![
            Line::from(Span::styled(
                "⚠ This walks system roots on this machine.",
                Style::default().fg(WARN).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                format!("Roots ({})", roots.len()),
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                truncate(&roots_list, 64),
                Style::default().fg(TEXT),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Expect a long run, heavy disk activity, and possible",
                Style::default().fg(MUTED),
            )),
            Line::from(Span::styled(
                "antivirus spikes — especially with Parallel scan mode.",
                Style::default().fg(MUTED),
            )),
            Line::from(Span::styled(
                "Prefer browsing specific folders when you can.",
                Style::default().fg(MUTED),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Continue only if you intentionally want a full-PC sweep.",
                Style::default().fg(WARN),
            )),
        ]);
        frame.render_widget(body, inner);
    }

    fn render_delete_mode_pick(
        &self,
        frame: &mut Frame,
        area: Rect,
        targets: &[DeleteTarget],
        cursor: usize,
    ) {
        let popup = centered_rect(area, 72, 58);
        frame.render_widget(Clear, popup);

        let bytes: u64 = targets.iter().filter_map(|t| t.known_bytes).sum();
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(DANGER))
            .style(Style::default().bg(PANEL).fg(TEXT))
            .title(Span::styled(
                " Choose delete mode ",
                Style::default().fg(WARN).add_modifier(Modifier::BOLD),
            ))
            .title_bottom(Span::styled(
                " ↑/↓  •  1/s Single  •  2/p Parallel  •  Enter confirm  •  Esc cancel ",
                Style::default().fg(MUTED),
            ));
        let inner = block.inner(popup).inner(Margin::new(1, 0));
        frame.render_widget(block, popup);

        let single_style = if cursor == 0 {
            Style::default()
                .fg(ACCENT)
                .add_modifier(Modifier::BOLD)
                .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
        } else {
            Style::default().fg(TEXT)
        };
        let parallel_style = if cursor == 1 {
            Style::default()
                .fg(WARN)
                .add_modifier(Modifier::BOLD)
                .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
        } else {
            Style::default().fg(TEXT)
        };

        let body = Paragraph::new(vec![
            Line::from(Span::styled(
                format!(
                    "About to remove {} path(s) totaling {}",
                    targets.len(),
                    format_bytes(bytes)
                ),
                Style::default().fg(MUTED),
            )),
            Line::from(""),
            Line::from(Span::styled(
                if cursor == 0 {
                    "▸  [1]  Single   — one folder at a time (safer)"
                } else {
                    "   [1]  Single   — one folder at a time (safer)"
                },
                single_style,
            )),
            Line::from(Span::styled(
                "       Best for low-core machines or busy disks / antivirus",
                Style::default().fg(MUTED),
            )),
            Line::from(""),
            Line::from(Span::styled(
                if cursor == 1 {
                    "▸  [2]  Parallel — concurrent removals (bounded pool)"
                } else {
                    "   [2]  Parallel — concurrent removals (bounded pool)"
                },
                parallel_style,
            )),
            Line::from(Span::styled(
                "       ⚠ Increases disk I/O and antivirus activity — use on capable SSDs",
                Style::default().fg(WARN),
            )),
        ]);
        frame.render_widget(body, inner);
    }

    fn render_scan_mode_pick(
        &self,
        frame: &mut Frame,
        area: Rect,
        roots: &[PathBuf],
        cursor: usize,
    ) {
        let popup = centered_rect(area, 70, 55);
        frame.render_widget(Clear, popup);

        let roots_preview = truncate(&join_roots(roots), 60);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(ACCENT))
            .style(Style::default().bg(PANEL).fg(TEXT))
            .title(Span::styled(
                " Choose scan mode ",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ))
            .title_bottom(Span::styled(
                " ↑/↓  •  1/s Single  •  2/p Parallel  •  Enter confirm  •  Esc cancel ",
                Style::default().fg(MUTED),
            ));
        let inner = block.inner(popup).inner(Margin::new(1, 0));
        frame.render_widget(block, popup);

        let single_style = if cursor == 0 {
            Style::default()
                .fg(ACCENT)
                .add_modifier(Modifier::BOLD)
                .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
        } else {
            Style::default().fg(TEXT)
        };
        let parallel_style = if cursor == 1 {
            Style::default()
                .fg(WARN)
                .add_modifier(Modifier::BOLD)
                .bg(Color::Rgb(0x2A, 0x1F, 0x3D))
        } else {
            Style::default().fg(TEXT)
        };

        let body = Paragraph::new(vec![
            Line::from(Span::styled(
                format!("Targets: {roots_preview}"),
                Style::default().fg(MUTED),
            )),
            Line::from(""),
            Line::from(Span::styled(
                if cursor == 0 {
                    "▸  [1]  Single   — safer on low-core / busy machines"
                } else {
                    "   [1]  Single   — safer on low-core / busy machines"
                },
                single_style,
            )),
            Line::from(Span::styled(
                "       Sequential walkdir, predictable CPU & disk use",
                Style::default().fg(MUTED),
            )),
            Line::from(""),
            Line::from(Span::styled(
                if cursor == 1 {
                    "▸  [2]  Parallel — faster on huge trees"
                } else {
                    "   [2]  Parallel — faster on huge trees"
                },
                parallel_style,
            )),
            Line::from(Span::styled(
                "       ⚠ Can spike CPU/disk I/O contention",
                Style::default().fg(WARN),
            )),
        ]);
        frame.render_widget(body, inner);
    }

    fn render_confirm_modal(&self, frame: &mut Frame, area: Rect, scroll: usize) {
        let count = self.selected_count();
        let bytes = self.selected_bytes();
        let paths: Vec<&Path> = self
            .items
            .iter()
            .filter(|i| i.selected)
            .map(|i| i.artifact.path.as_path())
            .collect();

        let popup = centered_rect(area, 72, 62);
        frame.render_widget(Clear, popup);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(DANGER))
            .style(Style::default().bg(Color::Rgb(0x1A, 0x10, 0x14)).fg(TEXT))
            .title(Span::styled(
                " Confirm delete ",
                Style::default().fg(WARN).add_modifier(Modifier::BOLD),
            ))
            .title_bottom(Span::styled(
                " y/Enter start  •  n/Esc cancel ",
                Style::default().fg(MUTED),
            ));

        let inner = block.inner(popup).inner(Margin::new(1, 0));
        frame.render_widget(block, popup);

        let chunks =
            Layout::vertical([Constraint::Length(5), Constraint::Min(3)]).areas::<2>(inner);

        let summary = Paragraph::new(vec![
            Line::from(vec![
                Span::styled("Permanently delete ", Style::default().fg(TEXT)),
                Span::styled(
                    format!("{count}"),
                    Style::default().fg(DANGER).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" path(s) totaling ", Style::default().fg(TEXT)),
                Span::styled(
                    format_bytes(bytes),
                    Style::default().fg(WARN).add_modifier(Modifier::BOLD),
                ),
                Span::styled("?", Style::default().fg(TEXT)),
            ]),
            Line::from(Span::styled(
                "This cannot be undone.",
                Style::default().fg(DANGER),
            )),
            Line::from(Span::styled(
                "Next you’ll pick Single or Parallel delete — then a live progress screen.",
                Style::default().fg(MUTED),
            )),
        ]);
        frame.render_widget(summary, chunks[0]);

        let visible = chunks[1].height as usize;
        let preview_lines: Vec<Line> = paths
            .iter()
            .skip(scroll)
            .take(visible.max(1))
            .map(|p| {
                Line::from(Span::styled(
                    format!(" • {}", p.display()),
                    Style::default().fg(MUTED),
                ))
            })
            .collect();
        frame.render_widget(
            Paragraph::new(preview_lines).wrap(Wrap { trim: true }),
            chunks[1],
        );
    }

    fn render_loading(&self, frame: &mut Frame, area: Rect, view: &LoadingView) {
        let popup = centered_rect(area, 64, 42);
        frame.render_widget(Clear, popup);

        let accent = match view.kind {
            LoadingKind::Deleting => WARN,
            _ => ACCENT,
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(accent))
            .style(Style::default().bg(PANEL).fg(TEXT))
            .title(Span::styled(
                format!(" {} {} ", self.spinner(), view.title),
                Style::default().fg(accent).add_modifier(Modifier::BOLD),
            ))
            .title_bottom(match view.kind {
                LoadingKind::Scanning | LoadingKind::Rescanning => Span::styled(
                    " Esc cancels wait  •  please keep this window open ",
                    Style::default().fg(MUTED),
                ),
                LoadingKind::Deleting => Span::styled(
                    " Live progress — locked files are skipped, remaining work continues ",
                    Style::default().fg(MUTED),
                ),
            });

        let inner = block.inner(popup).inner(Margin::new(2, 1));
        frame.render_widget(block, popup);

        let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(1),
        ])
        .areas::<4>(inner);

        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    truncate(&view.detail, chunks[0].width as usize),
                    Style::default().fg(TEXT),
                )),
                Line::from(Span::styled(
                    match view.kind {
                        LoadingKind::Deleting => {
                            "Windows may lock files briefly — progress updates after each folder."
                        }
                        _ => "Sizing large trees (node_modules / target) can take a minute.",
                    },
                    Style::default().fg(MUTED),
                )),
            ]),
            chunks[0],
        );

        if let Some((done, total)) = view.progress {
            let ratio = if total == 0 {
                0.0
            } else {
                done as f64 / total as f64
            };
            let gauge = Gauge::default()
                .gauge_style(Style::default().fg(accent).bg(Color::Rgb(0x22, 0x22, 0x30)))
                .ratio(ratio.clamp(0.0, 1.0))
                .label(format!("{done}/{total}"));
            frame.render_widget(gauge, chunks[1]);
        } else {
            frame.render_widget(
                Paragraph::new(Span::styled(
                    format!("{} working…", self.spinner()),
                    Style::default().fg(accent),
                ))
                .alignment(Alignment::Center),
                chunks[1],
            );
        }

        let stats = match view.kind {
            LoadingKind::Deleting => format!(
                "Freed so far: {}   Failures: {}",
                format_bytes(view.freed),
                view.failures
            ),
            _ => "Building artifact list…".into(),
        };
        frame.render_widget(
            Paragraph::new(Span::styled(stats, Style::default().fg(MUTED)))
                .alignment(Alignment::Center),
            chunks[2],
        );
    }
}

fn panel(title: &str) -> Block<'_> {
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .style(Style::default().bg(PANEL));
    if !title.is_empty() {
        block = block.title(Span::styled(title, Style::default().fg(TEXT)));
    }
    block
}

fn footer_bar(text: &str) -> Paragraph<'_> {
    Paragraph::new(Span::styled(text, Style::default().fg(MUTED)))
        .alignment(Alignment::Center)
        .block(panel(""))
}

fn list_subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut entries = Vec::new();
    let Ok(read) = fs::read_dir(dir) else {
        return entries;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            entries.push(path);
        }
    }
    entries.sort_by(|a, b| {
        let an = a
            .file_name()
            .map(|n| n.to_ascii_lowercase())
            .unwrap_or_default();
        let bn = b
            .file_name()
            .map(|n| n.to_ascii_lowercase())
            .unwrap_or_default();
        an.cmp(&bn)
    });
    entries
}

/// Top-level browse / whole-PC scan roots for the current OS.
fn list_system_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let mut drives = Vec::new();
        for letter in b'A'..=b'Z' {
            let path = PathBuf::from(format!("{}:\\", letter as char));
            if path.exists() {
                drives.push(path);
            }
        }
        drives
    }
    #[cfg(not(windows))]
    {
        let mut roots = Vec::new();
        for candidate in ["/", "/home", "/Users", "/mnt", "/media", "/Volumes"] {
            let path = PathBuf::from(candidate);
            if path.is_dir() && !roots.iter().any(|r| r == &path) {
                roots.push(path);
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let home = PathBuf::from(home);
            if home.is_dir() && !roots.iter().any(|r| r == &home) {
                roots.push(home);
            }
        }
        roots
    }
}

fn join_roots(roots: &[PathBuf]) -> String {
    roots
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn project_label(project: &Path, roots: &[PathBuf]) -> String {
    for root in roots {
        if let Ok(canon_root) = std::fs::canonicalize(root) {
            if let Ok(rel) = project.strip_prefix(&canon_root) {
                let s = rel.display().to_string();
                if !s.is_empty() {
                    return s;
                }
            }
        }
        if let Ok(rel) = project.strip_prefix(root) {
            let s = rel.display().to_string();
            if !s.is_empty() {
                return s;
            }
        }
    }
    let comps: Vec<_> = project
        .components()
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if comps.is_empty() {
        project.display().to_string()
    } else {
        let mut p = PathBuf::new();
        for c in comps {
            p.push(c);
        }
        p.display().to_string()
    }
}

fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    if max <= 1 {
        return "…".to_string();
    }
    let kept: String = s.chars().take(max - 1).collect();
    format!("{kept}…")
}

fn centered_rect(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let vertical = Layout::vertical([Constraint::Percentage(percent_y)]).flex(Flex::Center);
    let horizontal = Layout::horizontal([Constraint::Percentage(percent_x)]).flex(Flex::Center);
    let [centered] = vertical.areas(area);
    let [centered] = horizontal.areas(centered);
    centered
}
