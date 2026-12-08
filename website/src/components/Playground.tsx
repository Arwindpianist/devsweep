"use client";

import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
} from "react";
import {
  CASE_STUDY_PROFILES,
  PLAYGROUND_LOAD_EVENT,
  type PlaygroundPreset,
} from "@/lib/case-studies";
import {
  deleteDurationMs,
  filterByMinDays,
  formatBytes,
  formatDuration,
  GITHUB_URL,
  mergeProfiles,
  scanDurationMs,
  type Artifact,
  type DeleteMode,
  type MinDays,
  type ScanMode,
  type WorkspaceProfile,
} from "@/lib/demo-data";

type Phase = "idle" | "scanning" | "ready" | "confirm" | "deleting" | "done";

const ALL_PROFILES = mergeProfiles(CASE_STUDY_PROFILES);
const MODE_BTN =
  "min-h-11 min-w-11 flex-1 px-3 font-mono text-sm transition sm:flex-none";
const CONTROL_LABEL = "flex min-w-0 flex-col gap-1 text-xs text-muted";

export function Playground() {
  const initialRows = filterByMinDays(ALL_PROFILES[0].artifacts, 14);
  const [profileId, setProfileId] = useState(ALL_PROFILES[0].id);
  const [scanMode, setScanMode] = useState<ScanMode>("parallel");
  const [deleteMode, setDeleteMode] = useState<DeleteMode>("single");
  const [minDays, setMinDays] = useState<MinDays>(14);
  const [phase, setPhase] = useState<Phase>("ready");
  const [cold, setCold] = useState(false);
  const [cursor, setCursor] = useState(0);
  const [selected, setSelected] = useState<Set<string>>(
    () => new Set(initialRows.map((a) => a.id)),
  );
  const [visible, setVisible] = useState<Artifact[]>(initialRows);
  const [scanElapsed, setScanElapsed] = useState(() =>
    scanDurationMs("parallel", false),
  );
  const [scanProgress, setScanProgress] = useState(100);
  const [deleteProgress, setDeleteProgress] = useState({
    completed: 0,
    total: 0,
    freed: 0,
    current: "",
  });
  const [deleteElapsed, setDeleteElapsed] = useState(0);
  const [lastFreed, setLastFreed] = useState(0);
  const shellRef = useRef<HTMLDivElement>(null);
  const timers = useRef<number[]>([]);

  const profile = useMemo(
    () => ALL_PROFILES.find((p) => p.id === profileId) ?? ALL_PROFILES[0],
    [profileId],
  );

  const clearTimers = useCallback(() => {
    for (const id of timers.current) window.clearInterval(id);
    timers.current = [];
  }, []);

  useEffect(() => () => clearTimers(), [clearTimers]);

  const runScan = useCallback(
    (
      nextProfile: WorkspaceProfile = profile,
      forceCold = cold,
      mode: ScanMode = scanMode,
      days: MinDays = minDays,
    ) => {
      clearTimers();
      setPhase("scanning");
      setSelected(new Set());
      setCursor(0);
      setScanProgress(0);
      setScanElapsed(0);
      setLastFreed(0);

      const targetMs = scanDurationMs(mode, forceCold);
      const wallMs = Math.min(2400, Math.max(450, targetMs / 12));
      const started = performance.now();

      const tick = window.setInterval(() => {
        const wall = performance.now() - started;
        const ratio = Math.min(1, wall / wallMs);
        setScanProgress(ratio * 100);
        setScanElapsed(ratio * targetMs);
        if (ratio >= 1) {
          window.clearInterval(tick);
          const filtered = filterByMinDays(nextProfile.artifacts, days);
          setVisible(filtered);
          setSelected(new Set(filtered.map((a) => a.id)));
          setPhase("ready");
          setCold(false);
          setScanElapsed(targetMs);
          setScanProgress(100);
        }
      }, 32);
      timers.current.push(tick);
    },
    [clearTimers, cold, minDays, profile, scanMode],
  );

  const applyPreset = useCallback(
    (preset: PlaygroundPreset) => {
      const next =
        ALL_PROFILES.find((p) => p.id === preset.profileId) ?? ALL_PROFILES[0];
      setProfileId(next.id);
      setScanMode(preset.scanMode);
      setDeleteMode(preset.deleteMode);
      setMinDays(preset.minDays);
      setCold(preset.cold);
      runScan(next, preset.cold, preset.scanMode, preset.minDays);
      window.setTimeout(() => shellRef.current?.focus(), 50);
    },
    [runScan],
  );

  useEffect(() => {
    const onLoad = (event: Event) => {
      const detail = (event as CustomEvent<PlaygroundPreset>).detail;
      if (!detail) return;
      applyPreset(detail);
    };
    window.addEventListener(PLAYGROUND_LOAD_EVENT, onLoad);
    return () => window.removeEventListener(PLAYGROUND_LOAD_EVENT, onLoad);
  }, [applyPreset]);

  const selectedArtifacts = useMemo(
    () => visible.filter((a) => selected.has(a.id)),
    [visible, selected],
  );
  const selectedBytes = useMemo(
    () => selectedArtifacts.reduce((sum, a) => sum + a.sizeBytes, 0),
    [selectedArtifacts],
  );

  function toggleId(id: string) {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function startDelete() {
    if (selectedArtifacts.length === 0) return;
    setPhase("confirm");
  }

  function confirmDelete() {
    clearTimers();
    const targets = [...selectedArtifacts];
    const targetMs = deleteDurationMs(deleteMode, targets.length);
    const wallMs = Math.min(2800, Math.max(600, targetMs / 3));
    setPhase("deleting");
    setDeleteElapsed(0);
    setDeleteProgress({
      completed: 0,
      total: targets.length,
      freed: 0,
      current: targets[0]?.path ?? "",
    });

    const started = performance.now();
    let freed = 0;
    const tick = window.setInterval(() => {
      const wall = performance.now() - started;
      const ratio = Math.min(1, wall / wallMs);
      const completed = Math.min(
        targets.length,
        Math.floor(ratio * targets.length + 0.0001),
      );
      freed = targets
        .slice(0, Math.max(1, completed))
        .reduce((s, a) => s + a.sizeBytes, 0);
      if (ratio >= 1) freed = targets.reduce((s, a) => s + a.sizeBytes, 0);

      setDeleteElapsed(ratio * targetMs);
      setDeleteProgress({
        completed: ratio >= 1 ? targets.length : completed,
        total: targets.length,
        freed,
        current:
          targets[Math.min(targets.length - 1, completed)]?.path ??
          targets[targets.length - 1]?.path ??
          "",
      });

      if (ratio >= 1) {
        window.clearInterval(tick);
        setLastFreed(freed);
        setVisible((prev) => prev.filter((a) => !selected.has(a.id)));
        setSelected(new Set());
        setPhase("done");
        setDeleteElapsed(targetMs);
      }
    }, 40);
    timers.current.push(tick);
  }

  function onKey(e: KeyboardEvent<HTMLDivElement>) {
    if (phase === "scanning" || phase === "deleting") return;

    if (phase === "confirm") {
      if (e.key === "y" || e.key === "Enter") {
        e.preventDefault();
        confirmDelete();
      }
      if (e.key === "n" || e.key === "Escape") {
        e.preventDefault();
        setPhase("ready");
      }
      return;
    }

    if (phase !== "ready" && phase !== "done") return;

    if (e.key === "ArrowDown" || e.key === "j") {
      e.preventDefault();
      setCursor((c) => Math.min(visible.length - 1, c + 1));
    } else if (e.key === "ArrowUp" || e.key === "k") {
      e.preventDefault();
      setCursor((c) => Math.max(0, c - 1));
    } else if (e.key === " ") {
      e.preventDefault();
      const row = visible[cursor];
      if (row) toggleId(row.id);
    } else if (e.key === "a") {
      e.preventDefault();
      setSelected(new Set(visible.map((a) => a.id)));
    } else if (e.key === "n") {
      e.preventDefault();
      setSelected(new Set());
    } else if (e.key === "d" || e.key === "Enter") {
      e.preventDefault();
      startDelete();
    } else if (e.key === "r") {
      e.preventDefault();
      runScan();
    }
  }

  return (
    <section id="playground" className="border-t border-border-soft bg-surface">
      <div className="mx-auto max-w-6xl px-4 py-14 sm:px-5 sm:py-20">
        <div className="mb-8 max-w-2xl">
          <p className="mb-2 font-mono text-xs tracking-[0.16em] text-accent uppercase">
            Live playground
          </p>
          <h2 className="text-3xl font-semibold tracking-tight text-text sm:text-4xl">
            Try <span className="text-accent">devsweep</span> in the browser
          </h2>
          <p className="mt-3 text-muted">
            Touch- and keyboard-friendly TUI simulator with realistic sample
            workspaces. Feel scan modes, age filters, and delete progress before
            installing the native binary.
          </p>
        </div>

        <div className="mb-4 rounded-md border border-warn/30 bg-warn/5 px-4 py-3 text-sm text-warn">
          Browser sandbox - timings and sizes are simulated for demos. The real
          Rust binary runs natively on your machine with live filesystem I/O.
        </div>

        <div className="mb-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
          <label className={`${CONTROL_LABEL} sm:col-span-2 lg:col-span-1`}>
            Workspace
            <select
              value={profileId}
              onChange={(e) => {
                const next =
                  ALL_PROFILES.find((p) => p.id === e.target.value) ??
                  ALL_PROFILES[0];
                setProfileId(next.id);
                runScan(next, true);
              }}
              className="min-h-11 w-full rounded-md border border-border bg-panel px-3 font-mono text-sm text-text"
            >
              {ALL_PROFILES.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          </label>

          <fieldset className={CONTROL_LABEL}>
            <legend className="mb-1">Scan mode</legend>
            <div className="flex overflow-hidden rounded-md border border-border">
              {(["single", "parallel"] as const).map((mode) => (
                <button
                  key={mode}
                  type="button"
                  onClick={() => {
                    setScanMode(mode);
                    setCold(true);
                  }}
                  className={`${MODE_BTN} ${
                    scanMode === mode
                      ? "bg-accent text-black"
                      : "bg-panel text-muted hover:text-text"
                  }`}
                >
                  {mode}
                </button>
              ))}
            </div>
          </fieldset>

          <fieldset className={CONTROL_LABEL}>
            <legend className="mb-1">Delete mode</legend>
            <div className="flex overflow-hidden rounded-md border border-border">
              {(["single", "parallel"] as const).map((mode) => (
                <button
                  key={mode}
                  type="button"
                  onClick={() => setDeleteMode(mode)}
                  className={`${MODE_BTN} ${
                    deleteMode === mode
                      ? "bg-accent text-black"
                      : "bg-panel text-muted hover:text-text"
                  }`}
                >
                  {mode}
                </button>
              ))}
            </div>
          </fieldset>

          <fieldset className={CONTROL_LABEL}>
            <legend className="mb-1">--min-days</legend>
            <div className="flex overflow-hidden rounded-md border border-border">
              {([0, 14, 30, 90] as MinDays[]).map((d) => (
                <button
                  key={d}
                  type="button"
                  onClick={() => {
                    setMinDays(d);
                    if (phase === "ready" || phase === "done") {
                      const filtered = filterByMinDays(profile.artifacts, d);
                      setVisible(filtered);
                      setSelected(new Set(filtered.map((a) => a.id)));
                      setCursor(0);
                    }
                  }}
                  className={`${MODE_BTN} ${
                    minDays === d
                      ? "bg-accent text-black"
                      : "bg-panel text-muted hover:text-text"
                  }`}
                >
                  {d}
                </button>
              ))}
            </div>
          </fieldset>

          <div className="flex flex-col justify-end">
            <button
              type="button"
              onClick={() => runScan(profile, true)}
              disabled={phase === "scanning" || phase === "deleting"}
              className="min-h-11 w-full rounded-md border border-border bg-panel px-4 text-sm font-medium text-text transition hover:border-accent disabled:opacity-40"
            >
              Rescan
            </button>
          </div>
        </div>

        {(scanMode === "parallel" || deleteMode === "parallel") && (
          <div className="mb-4 space-y-2 text-sm">
            {scanMode === "parallel" && (
              <p className="rounded-md border border-warn/25 bg-panel px-3 py-2 text-warn">
                Parallel scan can spike CPU/disk I/O - prefer Single on low-core
                or busy machines.
              </p>
            )}
            {deleteMode === "parallel" && (
              <p className="rounded-md border border-warn/25 bg-panel px-3 py-2 text-warn">
                Parallel delete increases concurrent disk I/O and antivirus
                activity - prefer Single on lower-compute systems.
              </p>
            )}
          </div>
        )}

        <div
          ref={shellRef}
          tabIndex={0}
          onKeyDown={onKey}
          className="relative max-w-full overflow-hidden rounded-lg border border-border bg-bg outline-none focus-visible:ring-2 focus-visible:ring-accent/50"
        >
          <div className="flex flex-col gap-1 border-b border-border-soft px-3 py-2 font-mono text-[11px] text-muted sm:flex-row sm:items-center sm:justify-between sm:px-4 sm:text-xs">
            <span className="truncate">
              devsweep · {profile.name} · scan {scanMode} · delete {deleteMode}
            </span>
            <span className="shrink-0">
              {profile.totalGiB.toFixed(1)} GiB ·{" "}
              {profile.fileCount.toLocaleString()}+ files
            </span>
          </div>

          <div className="border-b border-border-soft px-3 py-2 font-mono text-[11px] leading-relaxed text-muted sm:px-4 sm:text-xs">
            Tap rows to toggle · ↑/↓ move · Space select · a/n all/none · d
            delete · r rescan
          </div>

          <div className="tui-scroll max-h-[28rem] max-w-full">
            <table className="w-full min-w-[36rem] border-collapse font-mono text-sm">
              <thead className="sticky top-0 z-10 bg-panel text-left text-xs text-muted">
                <tr>
                  <th className="px-3 py-2.5 font-medium">Sel</th>
                  <th className="px-3 py-2.5 font-medium">Project / artifact</th>
                  <th className="px-3 py-2.5 font-medium">Age</th>
                  <th className="px-3 py-2.5 font-medium">Files</th>
                  <th className="px-3 py-2.5 text-right font-medium">Size</th>
                </tr>
              </thead>
              <tbody>
                {phase === "idle" ||
                (phase === "scanning" && visible.length === 0) ? (
                  <tr>
                    <td
                      colSpan={5}
                      className="px-3 py-10 text-center text-muted"
                    >
                      Scanning workspace…
                    </td>
                  </tr>
                ) : visible.length === 0 ? (
                  <tr>
                    <td
                      colSpan={5}
                      className="px-3 py-10 text-center text-muted"
                    >
                      No artifacts match --min-days {minDays}. Try 0 or Rescan.
                    </td>
                  </tr>
                ) : (
                  visible.map((row, idx) => {
                    const active = idx === cursor;
                    const on = selected.has(row.id);
                    return (
                      <tr
                        key={row.id}
                        onClick={() => {
                          setCursor(idx);
                          toggleId(row.id);
                          shellRef.current?.focus();
                        }}
                        className={`min-h-11 cursor-pointer border-t border-border-soft ${
                          active ? "bg-accent/15 text-text" : "hover:bg-panel"
                        }`}
                      >
                        <td className="px-3 py-3 text-accent">
                          {on ? "[x]" : "[ ]"}
                        </td>
                        <td className="max-w-[14rem] px-3 py-3 sm:max-w-none">
                          <span className="text-muted">{row.project}\</span>
                          <span className="text-text">{row.kind}</span>
                        </td>
                        <td className="px-3 py-3 text-muted">{row.ageDays}d</td>
                        <td className="px-3 py-3 text-muted">
                          {row.fileCount.toLocaleString()}
                        </td>
                        <td className="px-3 py-3 text-right text-accent">
                          {formatBytes(row.sizeBytes)}
                        </td>
                      </tr>
                    );
                  })
                )}
              </tbody>
            </table>
          </div>

          <div className="flex flex-col gap-3 border-t border-border-soft px-3 py-3 font-mono text-xs sm:flex-row sm:items-center sm:justify-between sm:px-4">
            <div className="min-w-0 break-words text-muted">
              {phase === "scanning" && (
                <span>
                  scan {formatDuration(scanElapsed)} [{scanMode}
                  {cold ? " cold" : ""}] · {scanProgress.toFixed(0)}%
                </span>
              )}
              {(phase === "ready" ||
                phase === "done" ||
                phase === "confirm") && (
                <span>
                  {visible.length} shown · selected{" "}
                  {formatBytes(selectedBytes)} · last scan{" "}
                  {formatDuration(scanElapsed)} [{scanMode}]
                </span>
              )}
              {phase === "deleting" && (
                <span className="text-warn">
                  deleting {deleteProgress.completed}/{deleteProgress.total} ·
                  freed {formatBytes(deleteProgress.freed)} ·{" "}
                  {formatDuration(deleteElapsed)}
                </span>
              )}
            </div>
            <button
              type="button"
              disabled={
                selectedArtifacts.length === 0 ||
                phase === "scanning" ||
                phase === "deleting"
              }
              onClick={startDelete}
              className="min-h-11 w-full shrink-0 rounded-md bg-danger/90 px-4 font-sans text-sm font-semibold text-white transition hover:bg-danger disabled:opacity-40 sm:w-auto"
            >
              Delete selected
            </button>
          </div>

          {phase === "scanning" && (
            <div className="absolute inset-0 flex items-center justify-center bg-bg/70 p-4 backdrop-blur-[2px]">
              <div className="w-full max-w-xs rounded-lg border border-border bg-panel p-5 sm:max-w-sm">
                <p className="font-mono text-sm text-accent">Scanning…</p>
                <p className="mt-1 font-mono text-xs text-muted">
                  {scanMode} · target{" "}
                  {formatDuration(scanDurationMs(scanMode, cold))}
                </p>
                <div className="mt-4 h-2 overflow-hidden rounded-full bg-border-soft">
                  <div
                    className="h-full bg-accent transition-[width] duration-75"
                    style={{ width: `${scanProgress}%` }}
                  />
                </div>
              </div>
            </div>
          )}

          {phase === "confirm" && (
            <div className="absolute inset-0 flex items-end justify-center bg-bg/80 p-3 backdrop-blur-[2px] sm:items-center sm:p-4">
              <div className="max-h-[90%] w-full max-w-lg overflow-y-auto rounded-lg border border-danger/50 bg-panel p-4 shadow-xl sm:p-5">
                <h3 className="text-lg font-semibold text-warn">
                  Confirm delete
                </h3>
                <p className="mt-2 text-sm text-text">
                  Permanently delete{" "}
                  <span className="font-mono text-danger">
                    {selectedArtifacts.length}
                  </span>{" "}
                  path(s) totaling{" "}
                  <span className="font-mono text-warn">
                    {formatBytes(selectedBytes)}
                  </span>
                  ?
                </p>
                <p className="mt-1 text-sm text-muted">
                  Simulated only - mode: {deleteMode}. Press{" "}
                  <kbd className="font-mono text-text">y</kbd> / Enter or{" "}
                  <kbd className="font-mono text-text">n</kbd> / Esc.
                </p>
                <ul className="tui-scroll mt-4 max-h-40 font-mono text-xs text-muted">
                  {selectedArtifacts.map((a) => (
                    <li key={a.id} className="truncate py-0.5">
                      · {a.path}
                    </li>
                  ))}
                </ul>
                <div className="mt-5 flex flex-col gap-2 sm:flex-row">
                  <button
                    type="button"
                    onClick={confirmDelete}
                    className="min-h-11 flex-1 rounded-md bg-danger px-4 text-sm font-semibold text-white"
                  >
                    y - Delete
                  </button>
                  <button
                    type="button"
                    onClick={() => setPhase("ready")}
                    className="min-h-11 flex-1 rounded-md border border-border px-4 text-sm text-muted hover:text-text"
                  >
                    n - Cancel
                  </button>
                </div>
              </div>
            </div>
          )}

          {phase === "deleting" && (
            <div className="absolute inset-0 flex items-center justify-center bg-bg/70 p-4 backdrop-blur-[2px]">
              <div className="w-full max-w-xs rounded-lg border border-border bg-panel p-5 sm:max-w-sm">
                <p className="font-mono text-sm text-warn">Deleting…</p>
                <p className="mt-1 truncate font-mono text-xs text-muted">
                  {deleteProgress.current}
                </p>
                <div className="mt-4 h-2 overflow-hidden rounded-full bg-border-soft">
                  <div
                    className="h-full bg-warn transition-[width] duration-75"
                    style={{
                      width: `${
                        (deleteProgress.completed /
                          Math.max(1, deleteProgress.total)) *
                        100
                      }%`,
                    }}
                  />
                </div>
                <p className="mt-3 break-words font-mono text-xs text-muted">
                  {deleteProgress.completed}/{deleteProgress.total} · freed{" "}
                  {formatBytes(deleteProgress.freed)} ·{" "}
                  {formatDuration(deleteElapsed)} [{deleteMode}]
                </p>
              </div>
            </div>
          )}
        </div>

        {phase === "done" && (
          <div className="mt-6 rounded-lg border border-ok/30 bg-ok/5 px-4 py-5 sm:px-5">
            <p className="font-mono text-sm text-ok">
              Simulated cleanup complete - freed {formatBytes(lastFreed)} in{" "}
              {formatDuration(deleteElapsed)} [{deleteMode}]
            </p>
            <p className="mt-2 text-sm text-muted">
              Star <span className="text-text">devsweep</span> on GitHub if it
              saves you gigabytes.
            </p>
            <a
              href={GITHUB_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="mt-4 inline-flex min-h-11 items-center gap-2 rounded-md bg-accent px-4 text-sm font-semibold text-black hover:bg-accent-dim"
            >
              Star on GitHub
            </a>
          </div>
        )}
      </div>
    </section>
  );
}
