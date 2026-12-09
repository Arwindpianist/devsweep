import { CopyCommand } from "@/components/CopyCommand";
import { CrateVersionBadge } from "@/components/CrateVersionBadge";
import { CRATES_IO_URL, getCrateInfo } from "@/lib/crates";

export async function Install() {
  const info = await getCrateInfo();
  const versionLabel =
    info.version === "latest" ? "latest" : `v${info.version}`;

  const commands = [
    {
      label: `crates.io (${versionLabel})`,
      command: "cargo install rdevsweep",
    },
    {
      label: "Windows / macOS / Linux (from Git)",
      command: "cargo install --git https://github.com/arwindpianist/devsweep",
    },
    {
      label: "From source (release binary)",
      command:
        "git clone https://github.com/arwindpianist/devsweep.git && cd devsweep && cargo build --release",
    },
    {
      label: "Run the installed binary",
      command: "devsweep --help",
    },
  ];

  return (
    <section id="install" className="border-t border-border-soft">
      <div className="mx-auto max-w-6xl px-4 py-14 sm:px-5 sm:py-20">
        <p className="mb-2 font-mono text-xs tracking-[0.16em] text-accent uppercase">
          Install
        </p>
        <h2 className="text-3xl font-semibold tracking-tight text-text sm:text-4xl">
          Native Rust binary
        </h2>
        <p className="mt-3 max-w-xl text-muted">
          Install{" "}
          <a
            href={CRATES_IO_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="text-accent hover:underline"
          >
            rdevsweep
          </a>{" "}
          from crates.io. The package provides the{" "}
          <span className="font-mono text-text">devsweep</span> CLI/TUI binary.
          Version below tracks crates.io automatically.
        </p>

        <div className="mt-5">
          <CrateVersionBadge />
        </div>

        <div className="mt-10 grid gap-5">
          {commands.map((item) => (
            <div key={item.label} className="min-w-0">
              <p className="mb-2 text-sm text-muted">{item.label}</p>
              <CopyCommand command={item.command} />
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
