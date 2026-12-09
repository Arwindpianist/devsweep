"use client";

import { useState } from "react";
import { CRATES_BADGE_URL, CRATES_IO_URL } from "@/lib/crates";
import { GITHUB_URL } from "@/lib/demo-data";

const LINKS = [
  { href: "#playground", label: "Try it" },
  { href: "#case-studies", label: "Case studies" },
  { href: "#install", label: "Install" },
  { href: "#benchmarks", label: "Benchmarks" },
  { href: "#share", label: "Share" },
];

export function Nav() {
  const [open, setOpen] = useState(false);

  return (
    <header className="sticky top-0 z-40 border-b border-border-soft/80 bg-bg/85 backdrop-blur-md">
      <div className="mx-auto flex h-14 max-w-6xl items-center justify-between gap-3 px-4 sm:px-5">
        <a href="#top" className="group flex min-w-0 items-baseline gap-2">
          <span className="truncate font-semibold tracking-tight text-text">
            devsweep
          </span>
          <span className="hidden text-xs text-muted transition group-hover:text-accent sm:inline">
            by ADPMC
          </span>
        </a>

        <nav className="hidden items-center gap-5 text-sm text-muted lg:flex">
          {LINKS.map((link) => (
            <a key={link.href} href={link.href} className="hover:text-text">
              {link.label}
            </a>
          ))}
        </nav>

        <div className="flex items-center gap-2">
          <a
            href={CRATES_IO_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="hidden min-h-11 items-center sm:inline-flex"
            title="Latest version on crates.io"
          >
            {/* Live shield — updates from crates.io without redeploys */}
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src={CRATES_BADGE_URL}
              alt="crates.io version"
              className="h-5"
              height={20}
            />
          </a>
          <a
            href={GITHUB_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex min-h-11 items-center gap-2 rounded-md border border-border bg-panel px-3 text-sm font-medium text-text transition hover:border-accent hover:text-accent"
          >
            <StarIcon />
            <span className="sm:hidden">Star</span>
            <span className="hidden sm:inline">Star on GitHub</span>
          </a>
          <button
            type="button"
            className="inline-flex min-h-11 min-w-11 items-center justify-center rounded-md border border-border bg-panel text-text lg:hidden"
            aria-expanded={open}
            aria-controls="mobile-nav"
            aria-label={open ? "Close menu" : "Open menu"}
            onClick={() => setOpen((v) => !v)}
          >
            <MenuIcon open={open} />
          </button>
        </div>
      </div>

      {open && (
        <nav
          id="mobile-nav"
          className="border-t border-border-soft bg-panel px-4 py-3 lg:hidden"
        >
          <ul className="flex flex-col gap-1">
            {LINKS.map((link) => (
              <li key={link.href}>
                <a
                  href={link.href}
                  onClick={() => setOpen(false)}
                  className="flex min-h-11 items-center rounded-md px-3 text-sm text-muted hover:bg-bg hover:text-text"
                >
                  {link.label}
                </a>
              </li>
            ))}
          </ul>
        </nav>
      )}
    </header>
  );
}

function StarIcon() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 16 16"
      className="h-3.5 w-3.5 shrink-0 fill-current"
    >
      <path d="M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.75.75 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Z" />
    </svg>
  );
}

function MenuIcon({ open }: { open: boolean }) {
  return (
    <svg
      aria-hidden
      viewBox="0 0 16 16"
      className="h-4 w-4 stroke-current"
      fill="none"
      strokeWidth="1.6"
    >
      {open ? (
        <path d="M3 3l10 10M13 3 3 13" />
      ) : (
        <>
          <path d="M2.5 4.5h11" />
          <path d="M2.5 8h11" />
          <path d="M2.5 11.5h11" />
        </>
      )}
    </svg>
  );
}
