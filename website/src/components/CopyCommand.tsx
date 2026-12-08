"use client";

import { useState } from "react";

export function CopyCommand({ command }: { command: string }) {
  const [copied, setCopied] = useState(false);

  async function onCopy() {
    try {
      await navigator.clipboard.writeText(command);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div className="flex min-w-0 items-stretch overflow-hidden rounded-md border border-border bg-panel">
      <pre className="min-w-0 flex-1 overflow-x-auto px-3 py-3 font-mono text-xs text-text sm:px-4 sm:text-sm">
        <code className="whitespace-pre">{command}</code>
      </pre>
      <button
        type="button"
        onClick={onCopy}
        className="min-h-11 shrink-0 border-l border-border px-4 text-xs font-medium text-muted transition hover:bg-surface hover:text-accent"
      >
        {copied ? "Copied" : "Copy"}
      </button>
    </div>
  );
}
