"use client";

import { useState } from "react";
import { GITHUB_URL, shareUrls, SITE_URL } from "@/lib/demo-data";

type ShareLinksProps = {
  className?: string;
  compact?: boolean;
};

export function ShareLinks({ className = "", compact = false }: ShareLinksProps) {
  const [copied, setCopied] = useState(false);
  const urls = shareUrls(SITE_URL);

  async function copyLink() {
    try {
      await navigator.clipboard.writeText(SITE_URL);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  const btn =
    "inline-flex min-h-11 items-center justify-center gap-2 rounded-md border border-border bg-panel px-3.5 text-sm font-medium text-muted transition hover:border-accent hover:text-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/50";

  return (
    <div
      className={`flex flex-wrap items-center gap-2 ${className}`}
      role="group"
      aria-label="Share devsweep"
    >
      <a
        href={urls.twitter}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <XIcon />
        {compact ? "X" : "Share on X"}
      </a>
      <a
        href={urls.linkedin}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <LinkedInIcon />
        {compact ? "in" : "LinkedIn"}
      </a>
      <a
        href={urls.reddit}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <RedditIcon />
        Reddit
      </a>
      <button type="button" onClick={copyLink} className={btn}>
        <LinkIcon />
        {copied ? "Copied link" : "Copy link"}
      </button>
      <a
        href={GITHUB_URL}
        target="_blank"
        rel="noopener noreferrer"
        className="inline-flex min-h-11 items-center justify-center gap-2 rounded-md bg-accent px-3.5 text-sm font-semibold text-black transition hover:bg-accent-dim focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/50"
      >
        <StarIcon />
        {compact ? "Star" : "Star on GitHub"}
      </a>
    </div>
  );
}

function XIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M12.6.75h2.454l-5.36 6.142L16 15.25h-4.937l-3.867-5.07-4.425 5.07H.316l5.733-6.57L0 .75h5.063l3.495 4.633L12.601.75Zm-.86 13.028h1.36L4.323 2.145H2.865z" />
    </svg>
  );
}

function LinkedInIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M0 1.146C0 .513.526 0 1.175 0h13.65C15.474 0 16 .513 16 1.146v13.708c0 .633-.526 1.146-1.175 1.146H1.175C.526 16 0 15.487 0 14.854zm4.943 12.248V6.169H2.542v7.225zm-1.2-8.212c.837 0 1.358-.554 1.358-1.248-.015-.709-.52-1.248-1.342-1.248S2.4 3.226 2.4 3.934c0 .694.521 1.248 1.327 1.248zm4.908 8.212V9.359c0-.216.016-.432.08-.586.173-.431.568-.878 1.232-.878.869 0 1.216.662 1.216 1.634v3.865h2.401V9.25c0-2.22-1.184-3.252-2.764-3.252-1.274 0-1.845.7-2.165 1.193v.025h-.016l.016-.025V6.169h-2.4c.03.678 0 7.225 0 7.225z" />
    </svg>
  );
}

function RedditIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M6.167 8a.83.83 0 0 0-.83.83c0 .459.372.84.83.831a.831.831 0 0 0 0-1.661m1.843 3.647c.315 0 1.403-.038 1.976-.611a.146.146 0 0 0 0-.214c-.165-.165-.237-.236-.402-.236-.165 0-.236.071-.402.236-.45.45-1.31.45-1.76 0-.165-.165-.236-.236-.402-.236-.165 0-.236.071-.402.236a.146.146 0 0 0 0 .214c.573.573 1.661.611 1.976.611zM8 0a8 8 0 1 0 0 16A8 8 0 0 0 8 0m3.84 10.313c-.007.047-.047.118-.095.154-.4.306-1.06.546-1.986.556l-.047.001-.047-.001c-.926-.01-1.586-.25-1.986-.556-.047-.036-.087-.107-.095-.154-.01-.06.01-.125.055-.168.142-.14.327-.28.547-.392a3.2 3.2 0 0 1 .1-.762 2.47 2.47 0 0 1-.64-.39c-.19-.17-.32-.4-.32-.66 0-.46.37-.83.83-.83.2 0 .39.07.54.2a3.5 3.5 0 0 1 1.97-.58c.68 0 1.32.21 1.97.58.15-.13.34-.2.54-.2.46 0 .83.37.83.83 0 .26-.13.49-.32.66-.19.17-.41.3-.64.39.04.25.08.51.1.762.22.112.405.252.547.392.045.043.065.108.055.168zM9.833 8a.83.83 0 0 0-.83.83c0 .459.372.84.83.831a.831.831 0 0 0 0-1.661" />
    </svg>
  );
}

function LinkIcon() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 16 16"
      className="h-3.5 w-3.5 fill-none stroke-current"
      strokeWidth="1.5"
    >
      <path d="M6.5 9.5 9.5 6.5M7 11.5l-1.2 1.2a2.5 2.5 0 0 1-3.5-3.5L3.5 8M13 8l1.2-1.2a2.5 2.5 0 0 0-3.5-3.5L9.5 4.5" />
    </svg>
  );
}

function StarIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.75.75 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Z" />
    </svg>
  );
}
