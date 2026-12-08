import { CopyCommand } from "@/components/CopyCommand";

const COMMANDS = [
  {
    label: "Windows / macOS / Linux (from Git)",
    command: "cargo install --git https://github.com/arwindpianist/devsweep",
  },
  {
    label: "crates.io",
    command: "cargo install devsweep",
  },
  {
    label: "From source (release binary)",
    command:
      "git clone https://github.com/arwindpianist/devsweep.git && cd devsweep && cargo build --release",
  },
  {
    label: "Run TUI after install",
    command: "devsweep",
  },
];

export function Install() {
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
          Run on your machine for real filesystem scans. Copy a command and open
          the TUI with <span className="font-mono text-text">devsweep</span>.
        </p>

        <div className="mt-10 grid gap-5">
          {COMMANDS.map((item) => (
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
