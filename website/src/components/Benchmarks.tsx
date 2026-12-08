import Image from "next/image";

const ROWS = [
  {
    label: "Scan · single (cold)",
    value: "32.16s",
    note: "Sequential walkdir on ADPMC Monorepo (30.6 GiB / 500k+ files)",
  },
  {
    label: "Scan · parallel (warm cache)",
    value: "163ms",
    note: "jwalk + rayon with size cache hits",
  },
  {
    label: "Space reclaimable",
    value: "30.6 GiB",
    note: "Typical monorepo artifact surface in the demo profile",
  },
  {
    label: "Delete · parallel (SSD)",
    value: "~3-8x",
    note: "Faster concurrent removals vs single on capable multi-core SSDs",
  },
];

export function Benchmarks() {
  return (
    <section id="benchmarks" className="border-t border-border-soft bg-surface">
      <div className="mx-auto max-w-6xl px-4 py-14 sm:px-5 sm:py-20">
        <p className="mb-2 font-mono text-xs tracking-[0.16em] text-accent uppercase">
          Benchmarks
        </p>
        <h2 className="text-3xl font-semibold tracking-tight text-text sm:text-4xl">
          Single vs parallel
        </h2>
        <p className="mt-3 max-w-xl text-muted">
          Parallel mode wins on large trees and fast disks. Prefer single on
          low-core machines or when antivirus load is already high.
        </p>

        <div className="mt-10 grid gap-3 font-mono sm:grid-cols-2">
          {ROWS.map((row) => (
            <div
              key={row.label}
              className="min-w-0 rounded-lg border border-border bg-panel px-4 py-5 sm:px-5"
            >
              <p className="text-xs break-words text-muted">{row.label}</p>
              <p className="mt-2 text-3xl font-semibold tracking-tight text-accent">
                {row.value}
              </p>
              <p className="mt-2 text-xs leading-relaxed break-words text-muted">
                {row.note}
              </p>
            </div>
          ))}
        </div>

        <div className="mt-12 grid gap-6 lg:grid-cols-2">
          <figure className="min-w-0">
            <div className="overflow-hidden rounded-lg border border-border">
              <Image
                src="/screenshots/tree-view.png"
                alt="devsweep project tree with selected artifacts"
                width={1400}
                height={800}
                className="h-auto w-full"
                sizes="(max-width: 1024px) 100vw, 50vw"
              />
            </div>
            <figcaption className="mt-2 font-mono text-xs text-muted">
              Project tree · select reclaimable dirs
            </figcaption>
          </figure>
          <figure className="min-w-0">
            <div className="overflow-hidden rounded-lg border border-border">
              <Image
                src="/screenshots/confirm-modal.png"
                alt="devsweep delete confirmation modal"
                width={1400}
                height={800}
                className="h-auto w-full"
                sizes="(max-width: 1024px) 100vw, 50vw"
              />
            </div>
            <figcaption className="mt-2 font-mono text-xs text-muted">
              Confirm delete · Single or Parallel
            </figcaption>
          </figure>
        </div>
      </div>
    </section>
  );
}
