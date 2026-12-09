# devsweep

[![crates.io](https://img.shields.io/crates/v/rdevsweep.svg)](https://crates.io/crates/rdevsweep)
[![docs.rs](https://img.shields.io/docsrs/rdevsweep)](https://docs.rs/rdevsweep/latest/rdevsweep/)
[![downloads](https://img.shields.io/crates/d/rdevsweep.svg)](https://crates.io/crates/rdevsweep)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Fast parallel TUI & CLI developer artifact sweeper** by [Arwindpianist Multimedia & Consulting (ADPMC)](https://devsweep.arwindpianist.com).

Find and reclaim heavy build caches — `node_modules`, `target`, `.next`, `dist`/`build`, `.turbo`, `.cache` — with age gates, size caching, and Single/Parallel scan & delete modes.

> **Crate name:** [`rdevsweep`](https://crates.io/crates/rdevsweep) on crates.io (the `devsweep` crate name was already taken). Installing the crate provides the **`devsweep`** binary.
>
> Version badges above track [crates.io](https://crates.io/crates/rdevsweep) automatically — no manual README bumps after each release.

![Hub overview](https://raw.githubusercontent.com/Arwindpianist/devsweep/main/assets/screenshots/overview.png)

![Project tree](https://raw.githubusercontent.com/Arwindpianist/devsweep/main/assets/screenshots/tree-view.png)

![Delete confirmation](https://raw.githubusercontent.com/Arwindpianist/devsweep/main/assets/screenshots/confirm-modal.png)

## Features

- Interactive TUI hub, folder browser, project-grouped artifact tree
- Single or Parallel scan (`walkdir` vs `jwalk` + `rayon`) with persisted preference
- Single or Parallel delete with live progress, failure isolation, and timing
- On-disk size cache keyed by path + mtime
- Whole-PC scan option (with confirmation warning)
- Built-in PNG screenshots (`P` / `F12`) rendered from the live TUI buffer
- CLI modes: `--dry-run`, `--json`, `--clean`, `--yes`

## Install

### From crates.io

```bash
cargo install rdevsweep
devsweep --help
```

This installs the `devsweep` executable (not `rdevsweep`).

### From source

```bash
git clone https://github.com/arwindpianist/devsweep.git
cd devsweep
cargo build --release
```

Binary: `target/release/devsweep` (`.exe` on Windows)

```bash
cargo run --release
# or after install:
devsweep
```

## Quick start

```bash
devsweep
```

Opens the hub. Browse folders (`b`), mark roots (`Space`), scan (`s` / Enter on Scan), then delete selected artifacts.

```bash
devsweep --scan-mode parallel --all C:\Users\you\projects
devsweep --delete-mode parallel --yes --min-days 30 D:\old
devsweep --dry-run .
devsweep --json .
devsweep --demo-screenshots
```

`--scan-mode` / `--delete-mode` on the CLI apply to the current run only. Use the TUI toggles (`p` / `D`) to persist preferences.

### Detected artifacts

| Kind | Condition |
|------|-----------|
| `node_modules` | Parent contains `package.json` |
| `.next` | Next.js build output |
| `target` | Parent contains `Cargo.toml` |
| `dist` / `build` | Parent contains `package.json` or `pyproject.toml` |
| `.turbo` / `.cache` | Cache directories |

Traversal skips `.git` and does not descend into matched artifact folders.

## CLI flags

| Flag | Meaning |
|------|---------|
| `--all` | Include recently modified projects |
| `--min-days N` | Age gate (default 14) |
| `--scan-mode single\|parallel` | Walk strategy |
| `--delete-mode single\|parallel` | Delete strategy |
| `--no-cache` | Disable size cache |
| `--dry-run` | Print table only |
| `--json` | JSON summary |
| `--yes` | Delete every match |
| `--clean` | inquire prompts (non-TUI) |
| `--tui` | Force the Terminal UI |
| `--demo-screenshots` | Export marketing PNGs to `assets/screenshots/` |

Config persists under `%LOCALAPPDATA%\devsweep\` (Windows) / platform data dir.

## Screenshots

In the TUI, press **`P`** or **`F12`** to save a crisp PNG of the current screen to `assets/screenshots/`.

Regenerate marketing shots:

```bash
devsweep --demo-screenshots
```

Writes `overview.png`, `tree-view.png`, and `confirm-modal.png` under `./assets/screenshots/` (current working directory), not the cargo registry cache.

## Performance notes

- **Single** scan/delete — safer on low-core machines and busy disks/antivirus
- **Parallel** — faster on multi-core systems with fast SSDs; increases concurrent I/O and AV load

Rough local timings vary by tree size and disk; use Parallel when your machine can absorb the I/O spike.

## License

MIT © 2026 Arwindpianist Multimedia & Consulting

## Contact

- **Arwindpianist Multimedia & Consulting (ADPMC)**
- Arwin Kumar Sivakumar — [arwin@arwindpianist.com](mailto:arwin@arwindpianist.com)
- Homepage: [https://devsweep.arwindpianist.com](https://devsweep.arwindpianist.com)
- Repository: [https://github.com/arwindpianist/devsweep](https://github.com/arwindpianist/devsweep)
- crates.io: [https://crates.io/crates/rdevsweep](https://crates.io/crates/rdevsweep)
