import {
  ADPMC_MONOREPO,
  NEXT_RUST_MIXED,
  type DeleteMode,
  type MinDays,
  type ScanMode,
  type WorkspaceProfile,
  art,
} from "@/lib/demo-data";

export type CaseStudyLink = {
  label: string;
  href: string;
};

export type CaseStudy = {
  id: string;
  title: string;
  scenario: string;
  workflow: string;
  impact: string[];
  links: CaseStudyLink[];
  preset: PlaygroundPreset;
};

export type PlaygroundPreset = {
  profileId: string;
  scanMode: ScanMode;
  deleteMode: DeleteMode;
  minDays: MinDays;
  cold: boolean;
};

export const PLAYGROUND_LOAD_EVENT = "devsweep:load-preset";

export const HANDOVER_WORKSPACE: WorkspaceProfile = {
  id: "handover",
  name: "Handover / Archival Pack",
  description: "Strip build trees before zip, archive, or client handover",
  totalGiB: 9.4,
  fileCount: 186_400,
  artifacts: [
    art("h1", "client-portal", "node_modules", 55, 4.2, 98_000),
    art("h2", "client-portal", ".next", 40, 1.8, 31_200),
    art("h3", "billing-api", "target", 62, 2.6, 41_500),
    art("h4", "client-portal", "dist", 38, 0.55, 2_400),
    art("h5", "docs-site", ".next", 25, 0.25, 13_300),
  ],
};

export const TRAVEL_SPRINT: WorkspaceProfile = {
  id: "travel-sprint",
  name: "Travel / Low-Disk Sprint (12.8 GiB)",
  description: "Size-sorted reclaim before travel or tight storage windows",
  totalGiB: 12.8,
  fileCount: 271_900,
  artifacts: [
    art("t1", "prototype-a", "node_modules", 90, 5.1, 142_000),
    art("t2", "old-landing", ".next", 74, 2.9, 44_600),
    art("t3", "spike-rust", "target", 81, 2.7, 36_800),
    art("t4", "prototype-b", "node_modules", 48, 1.6, 39_200),
    art("t5", "prototype-a", ".turbo", 66, 0.35, 6_100),
    art("t6", "old-landing", "dist", 70, 0.15, 3_200),
  ],
};

export const POLYGLOT_STACK: WorkspaceProfile = {
  ...NEXT_RUST_MIXED,
  id: "polyglot",
  name: "Polyglot Node + Rust Stack",
  description: "Unified cleanup across JS/TS caches and Cargo target trees",
};

export const CASE_STUDY_PROFILES: WorkspaceProfile[] = [
  ADPMC_MONOREPO,
  HANDOVER_WORKSPACE,
  TRAVEL_SPRINT,
  POLYGLOT_STACK,
];

export const CASE_STUDIES: CaseStudy[] = [
  {
    id: "adpmc-agency",
    title: "Multi-Repo Client & Agency Workspace Cleanup",
    scenario:
      "An ADPMC agency machine holds dozens of client and internal repos. Stale node_modules and multi-gigabyte .next trees push the workspace past 500,000 files and 30.6 GiB of reclaimable artifacts. Active repos must stay protected while forgotten projects are swept.",
    workflow:
      "Run a single-threaded cold walk (~32.16s) to baseline I/O cost, then switch to parallel scanning with mtime size-cache hits (~163ms). Keep --min-days at 14 so recently touched repositories stay out of the delete set. Review the project tree, confirm selections, and delete with single mode when antivirus load is already high.",
    impact: [
      "30.6 GiB reclaimable across 500k+ files in the ADPMC Monorepo demo profile",
      "Cold single scan ~32.16s vs parallel warm cache ~163ms",
      "--min-days 14 keeps active workspaces out of accidental wipes",
    ],
    links: [
      { label: "Ratatui documentation", href: "https://ratatui.rs/" },
      { label: "jwalk on docs.rs", href: "https://docs.rs/jwalk/" },
      { label: "walkdir on docs.rs", href: "https://docs.rs/walkdir/" },
    ],
    preset: {
      profileId: "adpmc-monorepo",
      scanMode: "parallel",
      deleteMode: "single",
      minDays: 14,
      cold: false,
    },
  },
  {
    id: "handover",
    title: "Preparing a Repository for Handover, Archival, or Migration",
    scenario:
      "Before zipping a finished engagement or migrating a repo to a new host, heavy local build trees bloat the archive. Source, lockfiles, and config must remain untouched while .next, dist, target, and node_modules are stripped.",
    workflow:
      "Point the TUI at the project root, set --min-days to 0 so every matched artifact appears, scan in single mode for predictable disk load, select only build and dependency directories, then delete. The archive ships without regenerating dependencies for the recipient unless they choose to.",
    impact: [
      "9.4 GiB removed from the Handover / Archival Pack demo without touching source",
      "Keeps package.json, Cargo.toml, and lockfiles intact",
      "Faster zip/upload times after build trees are gone",
    ],
    links: [
      {
        label: "Next.js documentation",
        href: "https://nextjs.org/docs",
      },
      {
        label: "Cargo build cache reference",
        href: "https://doc.rust-lang.org/cargo/reference/build-cache.html",
      },
    ],
    preset: {
      profileId: "handover",
      scanMode: "single",
      deleteMode: "single",
      minDays: 0,
      cold: true,
    },
  },
  {
    id: "travel-sprint",
    title: "Pre-Flight Cleanup Before Travel or Tight Storage Sprints",
    scenario:
      "A laptop headed for travel or a low-disk sprint needs 10 to 15+ GiB back. Forgotten prototypes and bloated caches sit sorted by size, waiting for a selective sweep in one TUI session.",
    workflow:
      "Load the Travel / Low-Disk Sprint profile, sort by size descending in the simulator table, keep --min-days at 30 to prefer older prototypes, scan parallel on an SSD, then delete parallel if the machine has headroom. Cross-check ecosystem tools like npkill and cargo-sweep for language-specific workflows.",
    impact: [
      "12.8 GiB reclaimable in the travel sprint demo profile",
      "Largest artifacts surface first for fast triage",
      "One session covers Node caches and Rust target trees together",
    ],
    links: [
      {
        label: "npkill on GitHub",
        href: "https://github.com/voidcosmos/npkill",
      },
      {
        label: "cargo-sweep on GitHub",
        href: "https://github.com/holmgr/cargo-sweep",
      },
    ],
    preset: {
      profileId: "travel-sprint",
      scanMode: "parallel",
      deleteMode: "parallel",
      minDays: 30,
      cold: true,
    },
  },
  {
    id: "polyglot",
    title: "Polyglot & Full-Stack Workflows (Node/Next.js + Rust)",
    scenario:
      "Full-stack teams mix JavaScript/TypeScript caches (node_modules, .next, .turbo, dist) with Rust target directories. Switching tools per language slows cleanup. One CLI/TUI should cover both stacks and log exact elapsed times.",
    workflow:
      "Use the Polyglot Node + Rust Stack preset. Toggle single vs parallel scan and delete based on CPU and antivirus headroom. Rescan to compare logged durations, select mixed artifact kinds in one table, then run a simulated delete with live freed space and elapsed time.",
    impact: [
      "14.2 GiB across JS/TS and Rust artifacts in one view",
      "Mode switches adapt to machine compute headroom",
      "Elapsed scan and delete timings stay visible in the status bar",
    ],
    links: [
      {
        label: "Turborepo documentation",
        href: "https://turbo.build/repo/docs",
      },
      { label: "rayon on docs.rs", href: "https://docs.rs/rayon/" },
    ],
    preset: {
      profileId: "polyglot",
      scanMode: "parallel",
      deleteMode: "parallel",
      minDays: 14,
      cold: false,
    },
  },
];

export function dispatchPlaygroundPreset(preset: PlaygroundPreset) {
  if (typeof window === "undefined") return;
  window.dispatchEvent(
    new CustomEvent(PLAYGROUND_LOAD_EVENT, { detail: preset }),
  );
  const el = document.getElementById("playground");
  el?.scrollIntoView({ behavior: "smooth", block: "start" });
}
