<div align="center">

# Cargo Thin · カーゴ・シン

Free up space from Rust builds while keeping the programs you use.

[![Download for Linux](https://img.shields.io/badge/Download_for_Linux-89b4fa?style=flat&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/cargo-thin/releases/latest) [![Get help](https://img.shields.io/badge/Get_help-cba6f7?style=flat&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/cargo-thin/issues)

</div>

## Get started

Install on 64-bit Intel or AMD Linux. You can preview savings without deleting anything.

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/cargo-thin/main/install.sh | bash
```

## Try it out

- Run `cargo-thin --dry-run` in a project to see what you could free up.
- Run `cargo-thin` to choose projects and review the selection before cleaning.

Cleanup removes build caches, so your next build may take longer. Use `--keep-both` to keep both debug and release programs.

For scripts, cleaning every project under a folder requires both `--all` and `--yes`.

<details>
<summary>Keyboard shortcuts</summary>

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

</details>

<details>
<summary>Which files are kept</summary>

Cargo Thin scans the top level of `target/debug` and `target/release` for executable ELF files. The default policy keeps release binaries when available and falls back to debug binaries otherwise. When both profile directories exist, the default cleanup removes the debug directory and restores any selected debug binaries. Use `--keep-both` or press `p` to keep both sets, including tools built only in debug mode.

The cleaner removes build caches such as `deps/`, `incremental/`, `build/`, `.fingerprint/` and `examples/`. It stages selected binaries in `target/.cargo_thin_stage` and checks their size and ELF header after cleanup. If that staging directory already exists, cleanup stops for that project to protect any previous recovery files.

In headless mode, non-interactive cleanup requires **both** `--all` and `--yes` (even when only one project is found). Passing `--yes` without `--all` (unless `--dry-run` or `--json` is set) prints an error and exits with status code `2` without deleting anything. JSON output includes both estimates in bytes under `reclaimable.prefer_release` and `reclaimable.keep_both`. Individual binary sizes are file lengths.

</details>

<details>
<summary>How space savings are calculated</summary>

Run `cargo-thin --dry-run` to preview the current directory. For example, a build with a debug executable and several hard-linked Cargo artifacts produced this result.

```text
PROJECT       TARGET SIZE    RECLAIMABLE    SAVINGS    PRESERVED BINARIES
cargo-thin    646.35 MiB     602.44 MiB     93%        debug/cargo-thin
```

Cargo Thin measures allocated file blocks. When two names point to the same file, it counts that space once. The space is reclaimable only if cleanup removes every hard link. A link outside the project or a retained binary keeps the allocation in use.

The estimate covers the selected cleanup policy. Files that stay in place, such as `CACHEDIR.TAG` and generated documentation, add to the target size only. After cleanup, Cargo Thin measures the space again. A second preview of an unchanged project with the same policy shows `0 B` reclaimable.

Totals use binary units (1 MiB = 1,048,576 bytes). Directory overhead, open files, filesystem snapshots, shared extents and concurrent builds can affect the free space reported by the operating system.

</details>

[License](LICENSE)
