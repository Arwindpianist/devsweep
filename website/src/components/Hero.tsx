import Image from "next/image";
import { CrateVersionBadge } from "@/components/CrateVersionBadge";
import { GITHUB_URL } from "@/lib/demo-data";

export function Hero() {
  return (
    <section className="relative overflow-x-clip noise">
      <div
        className="pointer-events-none absolute inset-0 grid-fade"
        aria-hidden
      />
      <div className="relative mx-auto grid max-w-6xl gap-10 px-4 pb-14 pt-12 sm:px-5 sm:pb-16 sm:pt-16 lg:grid-cols-[1.05fr_1fr] lg:items-end lg:gap-12 lg:pb-24 lg:pt-24">
        <div className="animate-rise min-w-0">
          <p className="mb-4 text-sm font-medium tracking-[0.18em] text-accent uppercase">
            Arwindpianist Multimedia &amp; Consulting
          </p>
          <h1 className="max-w-xl text-4xl font-semibold tracking-tight text-text sm:text-6xl lg:text-7xl">
            devsweep
          </h1>
          <p className="mt-5 max-w-md text-base leading-relaxed text-muted sm:text-lg">
            Reclaim gigabytes of{" "}
            <span className="font-mono text-text">node_modules</span>,{" "}
            <span className="font-mono text-text">target</span>, and build caches
            with a fast Rust TUI.
          </p>
          <div className="mt-6">
            <CrateVersionBadge />
          </div>
          <div className="mt-8 flex flex-wrap items-center gap-3">
            <a
              href={GITHUB_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex min-h-11 items-center gap-2 rounded-md bg-accent px-5 text-sm font-semibold text-black transition hover:bg-accent-dim"
            >
              Star on GitHub
            </a>
            <a
              href="#playground"
              className="inline-flex min-h-11 items-center gap-2 rounded-md border border-border bg-panel px-5 text-sm font-medium text-text transition hover:border-accent"
            >
              Try the live playground
            </a>
          </div>
          <div className="mt-8 flex flex-wrap gap-x-6 gap-y-3 font-mono text-xs text-muted sm:text-sm">
            <p>
              <span className="text-accent">30.6 GiB</span> reclaimable
            </p>
            <p>
              <span className="text-ok">163ms</span> parallel warm scan
            </p>
            <p>
              <span className="text-warn">Single / Parallel</span> modes
            </p>
          </div>
        </div>

        <div className="animate-rise-delay relative min-w-0">
          <div className="overflow-hidden rounded-lg border border-border bg-panel shadow-[0_0_0_1px_rgba(189,147,249,0.08)]">
            <Image
              src="/screenshots/overview.png"
              alt="devsweep TUI hub - scan and clean developer artifacts"
              width={1600}
              height={900}
              priority
              className="h-auto w-full"
              sizes="(max-width: 1024px) 100vw, 50vw"
            />
          </div>
          <p className="mt-3 font-mono text-xs text-muted">
            Real TUI capture · ADPMC
          </p>
        </div>
      </div>
    </section>
  );
}
