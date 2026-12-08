export type ScanMode = "single" | "parallel";
export type DeleteMode = "single" | "parallel";
export type MinDays = 0 | 14 | 30 | 90;

export type Artifact = {
  id: string;
  project: string;
  kind: string;
  path: string;
  ageDays: number;
  sizeBytes: number;
  fileCount: number;
};

export type WorkspaceProfile = {
  id: string;
  name: string;
  description: string;
  totalGiB: number;
  fileCount: number;
  artifacts: Artifact[];
};

const GiB = 1024 ** 3;

export function art(
  id: string,
  project: string,
  kind: string,
  ageDays: number,
  sizeGiB: number,
  fileCount: number,
): Artifact {
  return {
    id,
    project,
    kind,
    path: `C:\\Users\\demo\\ADPMC\\${project}\\${kind}`,
    ageDays,
    sizeBytes: Math.round(sizeGiB * GiB),
    fileCount,
  };
}

/** Primary demo workspace — 30.6 GiB / 500k+ files. */
export const ADPMC_MONOREPO: WorkspaceProfile = {
  id: "adpmc-monorepo",
  name: "ADPMC Monorepo (30.6 GiB)",
  description: "Full-stack monorepo with Node, Next.js, and Rust crates",
  totalGiB: 30.6,
  fileCount: 664_480,
  artifacts: [
    art("a1", "apps\\web", "node_modules", 45, 11.8, 312_400),
    art("a2", "apps\\web", ".next", 8, 2.4, 48_200),
    art("a3", "apps\\api", "target", 32, 6.2, 95_100),
    art("a4", "packages\\ui", "node_modules", 40, 4.1, 89_300),
    art("a5", "apps\\dashboard", "node_modules", 22, 3.5, 72_800),
    art("a6", "apps\\dashboard", ".turbo", 5, 0.42, 12_400),
    art("a7", "tools\\cli", "target", 60, 1.8, 28_100),
    art("a8", "apps\\marketing", "dist", 15, 0.28, 4_180),
    art("a9", "apps\\marketing", ".cache", 11, 0.1, 2_000),
  ],
};

export const NEXT_RUST_MIXED: WorkspaceProfile = {
  id: "next-rust",
  name: "Next.js + Rust Mixed",
  description: "Two product apps sharing a Rust core",
  totalGiB: 14.2,
  fileCount: 248_600,
  artifacts: [
    art("b1", "frontend", "node_modules", 28, 6.4, 168_000),
    art("b2", "frontend", ".next", 3, 1.9, 36_500),
    art("b3", "core", "target", 51, 4.8, 38_200),
    art("b4", "frontend", ".turbo", 7, 0.6, 4_100),
    art("b5", "frontend", "dist", 12, 0.5, 1_800),
  ],
};

export const STARTER_WORKSPACE: WorkspaceProfile = {
  id: "starter",
  name: "Starter Workspace",
  description: "A smaller tree for quick demos",
  totalGiB: 3.8,
  fileCount: 64_200,
  artifacts: [
    art("c1", "app", "node_modules", 18, 2.6, 52_000),
    art("c2", "app", ".next", 2, 0.7, 9_800),
    art("c3", "app", ".turbo", 4, 0.3, 1_600),
    art("c4", "app", "dist", 9, 0.2, 800),
  ],
};

export const PROFILES: WorkspaceProfile[] = [
  ADPMC_MONOREPO,
  NEXT_RUST_MIXED,
  STARTER_WORKSPACE,
];

/** Extended later by case-study profiles in case-studies.ts via getAllProfiles(). */
export function mergeProfiles(
  extras: WorkspaceProfile[],
): WorkspaceProfile[] {
  const map = new Map<string, WorkspaceProfile>();
  for (const p of [...PROFILES, ...extras]) {
    map.set(p.id, p);
  }
  return [...map.values()];
}

export const GITHUB_URL = "https://github.com/arwindpianist/devsweep";
export const SITE_URL = "https://devsweep.arwindpianist.com";
export const ORG_URL = "https://arwindpianist.com/";
export const CRATES_IO_URL = "https://crates.io/crates/rdevsweep";
export const CONTACT_EMAIL = "arwin@arwindpianist.com";
export const ORG_NAME = "Arwindpianist Multimedia & Consulting (ADPMC)";

export const SHARE_TEXT =
  "devsweep - reclaim node_modules, target, and caches with a fast Rust TUI. By Arwindpianist Multimedia & Consulting (ADPMC).";

export const SHARE_TITLE = "devsweep by ADPMC";

export function shareUrls(url: string = SITE_URL) {
  const encodedUrl = encodeURIComponent(url);
  const encodedText = encodeURIComponent(SHARE_TEXT);
  const encodedTitle = encodeURIComponent(SHARE_TITLE);
  const encodedBluesky = encodeURIComponent(`${SHARE_TEXT} ${url}`);
  const encodedMailBody = encodeURIComponent(`${SHARE_TEXT}\n\n${url}`);
  return {
    twitter: `https://twitter.com/intent/tweet?text=${encodedText}&url=${encodedUrl}`,
    linkedin: `https://www.linkedin.com/sharing/share-offsite/?url=${encodedUrl}`,
    reddit: `https://www.reddit.com/submit?url=${encodedUrl}&title=${encodedTitle}`,
    facebook: `https://www.facebook.com/sharer/sharer.php?u=${encodedUrl}`,
    whatsapp: `https://wa.me/?text=${encodeURIComponent(`${SHARE_TEXT} ${url}`)}`,
    telegram: `https://t.me/share/url?url=${encodedUrl}&text=${encodedText}`,
    bluesky: `https://bsky.app/intent/compose?text=${encodedBluesky}`,
    hackernews: `https://news.ycombinator.com/submitlink?u=${encodedUrl}&t=${encodedTitle}`,
    email: `mailto:?subject=${encodedTitle}&body=${encodedMailBody}`,
  };
}

export function formatBytes(bytes: number): string {
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  if (unit === 0) return `${bytes} ${units[unit]}`;
  return `${value.toFixed(1)} ${units[unit]}`;
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${Math.round(ms)}ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(2)}s`;
  const secs = Math.floor(ms / 1000);
  return `${Math.floor(secs / 60)}m${String(secs % 60).padStart(2, "0")}s`;
}

/** Simulated wall timings matching the marketing benchmarks. */
export function scanDurationMs(mode: ScanMode, cold: boolean): number {
  if (mode === "parallel") return cold ? 1_840 : 163;
  return cold ? 32_160 : 4_280;
}

export function deleteDurationMs(
  mode: DeleteMode,
  itemCount: number,
): number {
  const perItem = mode === "parallel" ? 180 : 520;
  return Math.max(400, itemCount * perItem);
}

export function filterByMinDays(
  artifacts: Artifact[],
  minDays: MinDays,
): Artifact[] {
  if (minDays === 0) return artifacts;
  return artifacts.filter((a) => a.ageDays >= minDays);
}
