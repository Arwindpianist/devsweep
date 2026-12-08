"use client";

import {
  CASE_STUDIES,
  dispatchPlaygroundPreset,
  type CaseStudy,
} from "@/lib/case-studies";

export function CaseStudies() {
  return (
    <section id="case-studies" className="border-t border-border-soft bg-surface">
      <div className="mx-auto max-w-6xl px-4 py-14 sm:px-5 sm:py-20">
        <p className="mb-2 font-mono text-xs tracking-[0.16em] text-accent uppercase">
          Case studies
        </p>
        <h2 className="max-w-2xl text-3xl font-semibold tracking-tight text-text sm:text-4xl">
          Real cleanup scenarios from ADPMC workflows
        </h2>
        <p className="mt-3 max-w-2xl text-muted">
          Four developer situations where{" "}
          <span className="text-text">devsweep</span> earns its keep. Each card
          loads a matching dataset into the live TUI playground.
        </p>

        <div className="mt-12 grid gap-6 lg:grid-cols-2">
          {CASE_STUDIES.map((study) => (
            <CaseStudyCard key={study.id} study={study} />
          ))}
        </div>
      </div>
    </section>
  );
}

function CaseStudyCard({ study }: { study: CaseStudy }) {
  return (
    <article className="flex min-w-0 flex-col rounded-lg border border-border bg-panel p-5 sm:p-6">
      <h3 className="text-xl font-semibold tracking-tight text-text">
        {study.title}
      </h3>

      <div className="mt-5 space-y-4 text-sm leading-relaxed">
        <Block label="Scenario" body={study.scenario} />
        <Block label="Workflow & Evidence" body={study.workflow} />
        <div>
          <p className="mb-2 font-mono text-xs tracking-wide text-accent uppercase">
            Measured Impact
          </p>
          <ul className="space-y-1.5 text-muted">
            {study.impact.map((item) => (
              <li key={item} className="flex gap-2">
                <span className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-accent" />
                <span className="min-w-0 break-words">{item}</span>
              </li>
            ))}
          </ul>
        </div>
        <div>
          <p className="mb-2 font-mono text-xs tracking-wide text-accent uppercase">
            Reference Links
          </p>
          <ul className="flex flex-wrap gap-x-4 gap-y-2">
            {study.links.map((link) => (
              <li key={link.href}>
                <a
                  href={link.href}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="inline-flex min-h-11 items-center text-accent underline-offset-4 hover:underline"
                >
                  {link.label}
                </a>
              </li>
            ))}
          </ul>
        </div>
      </div>

      <div className="mt-6 grow" />
      <button
        type="button"
        onClick={() => dispatchPlaygroundPreset(study.preset)}
        className="mt-4 inline-flex min-h-11 w-full items-center justify-center rounded-md border border-border bg-bg px-4 text-sm font-medium text-text transition hover:border-accent hover:text-accent sm:w-auto"
      >
        Load in TUI Playground
      </button>
    </article>
  );
}

function Block({ label, body }: { label: string; body: string }) {
  return (
    <div>
      <p className="mb-2 font-mono text-xs tracking-wide text-accent uppercase">
        {label}
      </p>
      <p className="break-words text-muted">{body}</p>
    </div>
  );
}
