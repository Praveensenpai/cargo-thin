<div align="center">

# cargo-thin

**Clear heavy Rust build caches while keeping your compiled executables ready to run.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/cargo-thin/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/cargo-thin/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/cargo-thin?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="cargo-thin showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/hard-drive.svg?color=%23a6e3a1" width="16" height="16" /> | **Frees Huge Space** | Reclaims gigabytes of intermediate build files while keeping finished apps. |
| <img src="https://api.iconify.design/lucide/eye.svg?color=%2389b4fa" width="16" height="16" /> | **Preview First** | Shows exact reclaimable space per project with `--dry-run` or `--json`. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23f9e2af" width="16" height="16" /> | **Safe Automation** | Requires both `--all` and `--yes` for non-interactive cleanup. |
| <img src="https://api.iconify.design/lucide/layers.svg?color=%23cba6f7" width="16" height="16" /> | **Flexible Policies** | Keep release builds only, or keep both release and debug binaries (`-p`). |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/cargo-thin/main/install.sh | bash
```

Update anytime:

```bash
cargo-thin update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/cargo-thin.git
cd cargo-thin && cargo install --path .
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
cargo-thin                         # Open interactive picker
cargo-thin --path ~/Projects --dry-run
cargo-thin --path ~/Projects --all --yes
cargo-thin --path ~/Projects --json
```

Passing `--yes` alone without `--all` safely exits with code `2` without deleting anything.

Keys: `j/k` move, `Space` toggle, `a` select all, `s` sort, `p` policy, `c` clean, `q` quit.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
