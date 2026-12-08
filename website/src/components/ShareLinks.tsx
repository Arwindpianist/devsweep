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
        href={urls.facebook}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <FacebookIcon />
        {compact ? "FB" : "Facebook"}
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
      <a
        href={urls.bluesky}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <BlueskyIcon />
        Bluesky
      </a>
      <a
        href={urls.hackernews}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <HackerNewsIcon />
        {compact ? "HN" : "Hacker News"}
      </a>
      <a
        href={urls.whatsapp}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <WhatsAppIcon />
        WhatsApp
      </a>
      <a
        href={urls.telegram}
        target="_blank"
        rel="noopener noreferrer"
        className={btn}
      >
        <TelegramIcon />
        Telegram
      </a>
      <a href={urls.email} className={btn}>
        <EmailIcon />
        Email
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

function FacebookIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M16 8.049c0-4.446-3.582-8.05-8-8.05C3.58 0-.002 3.603-.002 8.049c0 4.017 2.926 7.347 6.75 7.951v-5.625h-2.03V8.05H6.75V6.275c0-2.017 1.195-3.131 3.022-3.131.876 0 1.791.157 1.791.157v1.98h-1.009c-.993 0-1.303.621-1.303 1.258v1.51h2.218l-.354 2.326H9.25V16c3.824-.604 6.75-3.934 6.75-7.951" />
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

function BlueskyIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M3.468 1.948C5.303 3.325 7.276 6.118 8 7.616c.725-1.498 2.697-4.29 4.532-5.668C13.855.955 16 .186 16 2.632c0 .489-.28 4.105-.444 4.692-.572 2.04-2.653 2.561-4.504 2.246 3.236.551 4.06 2.376 2.28 4.2-3.376 3.461-6.11-1.732-6.589-3.944h-.001c-.48 2.22-3.161 7.405-6.588 3.944-1.778-1.824-.956-3.65 2.28-4.2C2.653 9.885 1.017 9.364.444 7.324.28 6.737 0 3.121 0 2.632 0 .186 2.145.955 3.468 1.948Z" />
    </svg>
  );
}

function HackerNewsIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M0 0v16h16V0zm8.528 9.3H7.127l-2.5-4.95h1.45l1.55 3.35 1.55-3.35h1.4zm.672 1.45v2.85h-1.4V10.75z" />
    </svg>
  );
}

function WhatsAppIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M13.601 2.326A7.85 7.85 0 0 0 7.994 0C3.627 0 .068 3.558.064 7.926c0 1.399.366 2.76 1.057 3.965L0 16l4.204-1.102a7.9 7.9 0 0 0 3.79.965h.004c4.368 0 7.926-3.558 7.93-7.93A7.9 7.9 0 0 0 13.6 2.326zM7.994 14.521a6.6 6.6 0 0 1-3.356-.92l-.24-.144-2.494.654.666-2.433-.156-.251a6.56 6.56 0 0 1-1.007-3.505c0-3.626 2.957-6.584 6.591-6.584a6.56 6.56 0 0 1 4.66 1.931 6.56 6.56 0 0 1 1.928 4.66c-.004 3.639-2.961 6.592-6.592 6.592m3.615-4.934c-.197-.099-1.17-.578-1.353-.646-.182-.065-.315-.099-.445.099-.133.197-.513.646-.627.775-.114.133-.232.148-.43.05-.197-.1-.836-.308-1.592-.985-.59-.525-.985-1.175-1.103-1.372-.114-.198-.012-.304.086-.403.087-.088.197-.232.296-.346.1-.114.133-.198.198-.33.065-.134.034-.248-.015-.347-.05-.099-.445-1.076-.612-1.47-.16-.389-.323-.335-.445-.34-.114-.007-.247-.007-.38-.007a.73.73 0 0 0-.529.247c-.182.198-.691.677-.691 1.654s.71 1.916.81 2.049c.098.133 1.394 2.132 3.383 2.992.47.205.84.326 1.129.418.475.152.904.129 1.246.08.38-.058 1.171-.48 1.338-.941.164-.464.164-.86.114-.94-.05-.084-.182-.133-.38-.232" />
    </svg>
  );
}

function TelegramIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="h-3.5 w-3.5 fill-current">
      <path d="M15.964.686a.5.5 0 0 0-.65-.65L.565 7.433a.5.5 0 0 0 .063.941l4.71 1.57L8.23 15.37a.5.5 0 0 0 .94-.064z" />
    </svg>
  );
}

function EmailIcon() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 16 16"
      className="h-3.5 w-3.5 fill-none stroke-current"
      strokeWidth="1.5"
    >
      <rect x="1.5" y="3" width="13" height="10" rx="1.5" />
      <path d="m2.5 4.5 5.5 4 5.5-4" />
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
