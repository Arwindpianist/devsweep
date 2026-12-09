import {
  CRATES_BADGE_URL,
  CRATES_IO_URL,
  getCrateInfo,
} from "@/lib/crates";

type Props = {
  /** Show the shields.io SVG (always live from crates.io). */
  showShield?: boolean;
  /** Show a text pill with the fetched version. */
  showText?: boolean;
  className?: string;
};

/** Live crates.io version — shield + optional text, no manual bumps. */
export async function CrateVersionBadge({
  showShield = true,
  showText = true,
  className = "",
}: Props) {
  const info = await getCrateInfo();
  const label =
    info.version === "latest" ? "crates.io" : `v${info.version}`;

  return (
    <a
      href={CRATES_IO_URL}
      target="_blank"
      rel="noopener noreferrer"
      className={`inline-flex flex-wrap items-center gap-2 ${className}`}
      title={`rdevsweep on crates.io (${label})`}
    >
      {showShield && (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={CRATES_BADGE_URL}
          alt={`crates.io version for rdevsweep`}
          className="h-5"
          height={20}
        />
      )}
      {showText && (
        <span className="font-mono text-xs text-muted">
          <span className="text-accent">{label}</span>
          <span className="text-muted"> · cargo install rdevsweep</span>
        </span>
      )}
    </a>
  );
}
