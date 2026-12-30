<div align="center">

# Cargo Thin (カーゴ・シン)

[![Latest Release](https://img.shields.io/github/v/release/Praveensenpai/cargo-thin?style=flat-square&color=orange)](https://github.com/Praveensenpai/cargo-thin/releases)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-linux--x86__64-informational?style=flat-square)](https://github.com/Praveensenpai/cargo-thin)
[![Built with Ratatui](https://img.shields.io/badge/TUI-Ratatui%200.30-purple?style=flat-square)](https://ratatui.rs)

Cargo Thin removes Rust build caches while keeping compiled Linux executables at their original paths. Preview disk savings for one project or inspect several projects in the terminal.

</div>

## How much space will cleanup free?

Run `cargo-thin --dry-run` to preview the current directory. For example, a build with a debug executable and several hard-linked Cargo artifacts produced this result.

```text
PROJECT       TARGET SIZE    RECLAIMABLE    SAVINGS    PRESERVED BINARIES
cargo-thin    646.35 MiB     602.44 MiB     93%        debug/cargo-thin
```

Cargo Thin measures allocated file blocks. When two names point to the same file, it counts that space once. The space is reclaimable only if cleanup removes every hard link. A link outside the project or a retained binary keeps the allocation in use.

The estimate covers the selected cleanup policy. Files that stay in place, such as `CACHEDIR.TAG` and generated documentation, add to the target size only. After cleanup, Cargo Thin measures the space again. A second preview of an unchanged project with the same policy shows `0 B` reclaimable.

Totals use binary units (1 MiB = 1,048,576 bytes). Directory overhead, open files, filesystem snapshots, shared extents and concurrent builds can affect the free space reported by the operating system.

## Quick start

### Install on Linux

No Rust toolchain required. The installer downloads the prebuilt `x86_64-unknown-linux-gnu` binary, verifies its SHA-256 checksum, and places it in `~/.local/bin`:

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/cargo-thin/main/install.sh | bash
```

> [!TIP]
> Pin a specific release or choose another install directory:
> ```bash
> curl -fsSL https://raw.githubusercontent.com/Praveensenpai/cargo-thin/main/install.sh | bash -s -- --version v0.2.1 --dir ~/.cargo/bin
> ```

### Build from source

```bash
git clone https://github.com/Praveensenpai/cargo-thin.git
cd cargo-thin
cargo install --path .
```

### Manual install

Download `cargo-thin-x86_64-linux.tar.gz` from the [latest release](https://github.com/Praveensenpai/cargo-thin/releases/latest), check it against the published `.sha256`, then:

```bash
tar -xzf cargo-thin-x86_64-linux.tar.gz
install -Dm 755 cargo-thin ~/.local/bin/cargo-thin
```

### Launch Interactive TUI

```bash
# Launch interactive TUI for current workspace
cargo-thin

# Or inspect a specific directory
cargo-thin --path ~/Projects
```

### Non-Interactive / Scriptable CLI

```bash
# Dry-run audit (prints sorted table without touching files)
cargo-thin --path ~/Projects --dry-run

# Clean all projects non-interactively (both --all and --yes are required)
cargo-thin --path ~/Projects --all --yes

# JSON export for CI / disk monitoring
cargo-thin --path ~/Projects --json
```

---

## Keyboard shortcuts

| Key | Action |
|:---|:---|
| <kbd>j</kbd> / <kbd>↓</kbd> | Move cursor down |
| <kbd>k</kbd> / <kbd>↑</kbd> | Move cursor up |
| <kbd>Space</kbd> | Toggle project selection `[]` |
| <kbd>a</kbd> | Select All / Deselect All |
| <kbd>s</kbd> | Cycle sort order (*Target Size Desc* → *Reclaimable Desc* → *Name Asc*) |
| <kbd>p</kbd> | Toggle preservation policy (*Prefer Release* vs *Keep Both*) |
| <kbd>c</kbd> | Open confirmation modal & clean selected |
| <kbd>?</kbd> | Open help dialog |
| <kbd>q</kbd> / <kbd>Ctrl+C</kbd> | Quit application |

---

## Cleanup policy

Cargo Thin scans the top level of `target/debug` and `target/release` for executable ELF files. The default policy keeps release binaries when available and falls back to debug binaries otherwise. When both profile directories exist, the default cleanup removes the debug directory and restores any selected debug binaries. Use `--keep-both` or press `p` to keep both sets, including tools built only in debug mode.

The cleaner removes build caches such as `deps/`, `incremental/`, `build/`, `.fingerprint/` and `examples/`. It stages selected binaries in `target/.cargo_thin_stage` and checks their size and ELF header after cleanup. If that staging directory already exists, cleanup stops for that project to protect any previous recovery files.

In headless mode, non-interactive cleanup requires **both** `--all` and `--yes` (even when only one project is found). Passing `--yes` without `--all` (unless `--dry-run` or `--json` is set) prints an error and exits with status code `2` without deleting anything. JSON output includes both estimates in bytes under `reclaimable.prefer_release` and `reclaimable.keep_both`. Individual binary sizes are file lengths.

## License

[MIT or Apache-2.0](LICENSE)
