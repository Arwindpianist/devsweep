import { ShareLinks } from "@/components/ShareLinks";
import { CRATES_BADGE_URL, CRATES_IO_URL } from "@/lib/crates";
import {
  CONTACT_EMAIL,
  CRATES_IO_URL,
  GITHUB_URL,
  ORG_NAME,
  ORG_URL,
  SITE_URL,
} from "@/lib/demo-data";

export function Footer() {
  return (
    <footer className="border-t border-border-soft bg-bg">
      <div className="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-14 sm:px-5">
        <div className="flex flex-col gap-8 sm:flex-row sm:items-start sm:justify-between">
          <div className="min-w-0">
            <p className="text-lg font-semibold tracking-tight text-text">
              devsweep
            </p>
            <p className="mt-2 max-w-sm text-sm text-muted">
              Fast parallel TUI &amp; CLI developer artifact sweeper by{" "}
              <a
                href={ORG_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="text-accent hover:underline"
              >
                {ORG_NAME}
              </a>
              .
            </p>
            <p className="mt-4 text-sm text-muted">
              <a
                href={`mailto:${CONTACT_EMAIL}`}
                className="text-accent hover:underline"
              >
                {CONTACT_EMAIL}
              </a>
            </p>
            <a
              href={CRATES_IO_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="mt-4 inline-flex"
              title="Latest version on crates.io"
            >
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img
                src={CRATES_BADGE_URL}
                alt="crates.io version"
                className="h-5"
                height={20}
              />
            </a>
          </div>
          <div className="flex flex-col gap-2 text-sm text-muted">
            <a href={SITE_URL} className="hover:text-text">
              {SITE_URL.replace("https://", "")}
            </a>
            <a
              href={ORG_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="hover:text-text"
            >
              arwindpianist.com
            </a>
            <a
              href={GITHUB_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="hover:text-text"
            >
              GitHub repository
            </a>
            <a
              href={CRATES_IO_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="hover:text-text"
            >
              crates.io/crates/rdevsweep
            </a>
            <a href="#playground" className="hover:text-text">
              Live playground
            </a>
            <a href="#share" className="hover:text-text">
              Share
            </a>
          </div>
        </div>

        <div>
          <p className="mb-3 text-xs tracking-[0.14em] text-muted uppercase">
            Share
          </p>
          <ShareLinks compact />
        </div>
      </div>
      <div className="border-t border-border-soft">
        <div className="mx-auto flex max-w-6xl flex-col gap-2 px-4 py-6 text-xs text-muted sm:flex-row sm:items-center sm:justify-between sm:px-5">
          <p>
            © 2026{" "}
            <a
              href={ORG_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="hover:text-accent"
            >
              {ORG_NAME}
            </a>
            . MIT License.
          </p>
          <p>Built for developers who hate waiting on disk cleanup.</p>
        </div>
      </div>
    </footer>
  );
}
