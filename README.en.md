# Equation Solver (calculatorcli)

[راهنمای فارسی](README.md) · [Latest release and downloads](https://github.com/amirHosseinM-7/calculatorcli/releases/latest)

A native desktop calculator and equation solver for **Windows, macOS and Linux**. It ships both a graphical interface (Iced) and a terminal mode. Persian is the default language; pass `--en` for English.

## Features

- Exact solutions for linear, quadratic, cubic and quartic equations, with simplified radicals and decimal approximations
- Higher-degree equations via exact factoring with a high-precision numerical fallback
- Radical and rational equations, plus systems of linear equations
- Step-by-step working, plots, history and copy-to-clipboard
- Persian and mathematical fonts are embedded in the binary — nothing to install
- Proper right-to-left shaping for Persian text
- ANSI colours only when writing to a real terminal and `NO_COLOR` is unset

## Downloads

Grab the right archive from the [latest release](https://github.com/amirHosseinM-7/calculatorcli/releases/latest):

| OS | Asset | Notes |
| --- | --- | --- |
| Windows 10/11 (x64) | `calculatorcli-v…-windows-x86_64.zip` | contains `calculatorcli.exe` |
| macOS Apple Silicon | `calculatorcli-v…-macos-aarch64.tar.gz` | M1/M2/M3/M4/M5 |
| macOS Intel | `calculatorcli-v…-macos-x86_64.tar.gz` | or Rosetta 2 on Apple Silicon |
| Linux x86_64 | `calculatorcli-v…-linux-x86_64.tar.gz` | most distributions |
| Linux aarch64 | `calculatorcli-v…-linux-aarch64.tar.gz` | ARM64 boards |

Verify a download with the `checksums.txt` file in the same release.

## Windows guide (detailed)

The Windows build is a single self-contained executable. **You do not need Rust, Python or extra libraries.**

1. Download `calculatorcli-v…-windows-x86_64.zip` from the release page.
2. Right-click it → **Extract All…**, or run
   `Expand-Archive .\calculatorcli-v0.1.0-windows-x86_64.zip -DestinationPath .\calculatorcli` in PowerShell.
3. Open the extracted folder and double-click `calculatorcli.exe`. No console window stays open in GUI mode.

Run it from PowerShell or CMD with:

```powershell
.\calculatorcli.exe              # Persian GUI
.\calculatorcli.exe --en         # English GUI
.\calculatorcli.exe --cli        # terminal calculator
.\calculatorcli.exe --cli --en   # terminal in English
.\calculatorcli.exe --version
```

Always include the `.\` prefix in PowerShell — otherwise it looks for a command on `PATH` and prints `'calculatorcli.exe' is not recognized`. A full path such as `C:\Users\You\Desktop\calculatorcli\calculatorcli.exe` works too.

| Symptom | Fix |
| --- | --- |
| **Windows protected your PC** (SmartScreen) | The binary is unsigned. Click **More info → Run anyway**. Check its SHA-256 with `Get-FileHash calculatorcli.exe -Algorithm SHA256` and compare with `checksums.txt`. |
| Antivirus quarantine | Unsigned Rust binaries occasionally trigger false positives. After verifying the hash, choose **Allow on device** in Protection history. |
| Garbled Persian characters | Use **Windows Terminal**, or run `chcp 65001` in CMD. The app also switches its own output to UTF-8. |
| A black window closes immediately | Run from inside the extracted folder, not directly from the ZIP; avoid very long paths. |
| Execution policy error | `.exe` files are not subject to PowerShell's execution policy (that only affects `.ps1` scripts). For a script you wrote, use `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass`. |
| Missing DLL message | Extract the whole ZIP. The x64 build needs 64-bit Windows 10/11. |

To uninstall, delete the extracted folder — nothing is written to the registry and no service is installed.

## macOS

```bash
tar -xzf calculatorcli-v…-macos-aarch64.tar.gz
cd calculatorcli-v…-macos-aarch64
xattr -d com.apple.quarantine calculatorcli   # if Gatekeeper blocks it
./calculatorcli                               # Persian GUI
./calculatorcli --cli                         # terminal mode
```

Intel Macs should use the `macos-x86_64` archive.

## Linux

```bash
tar -xzf calculatorcli-v…-linux-x86_64.tar.gz
cd calculatorcli-v…-linux-x86_64
chmod +x calculatorcli
./calculatorcli --en
./calculatorcli --cli --fa
```

A graphical session (X11 or Wayland) is needed for the GUI; `--cli` also works on headless servers. Minimal systems may need `libxkbcommon`, `libwayland` and `libx11` packages.

## Build from source

Install stable Rust from [rustup.rs](https://rustup.rs), then:

```bash
git clone https://github.com/amirHosseinM-7/calculatorcli.git
cd calculatorcli
cargo test --locked
cargo run --release
cargo run --release -- --cli
```

To cross-build locally:

```bash
rustup target add x86_64-pc-windows-gnu      # needs mingw-w64 linker
cargo build --release --locked --target x86_64-pc-windows-gnu
rustup target add x86_64-unknown-linux-gnu   # needs a Linux cross linker
cargo build --release --locked --target x86_64-unknown-linux-gnu
```

The workflow in `.github/workflows/release.yml` builds natively on all five targets whenever a `v…` tag is pushed.

## Usage

| Flag | Effect |
| --- | --- |
| none | Persian GUI |
| `--en` / `--english` | English GUI |
| `--fa` / `--persian` | Persian (default) |
| `--lang=fa` / `--lang=en` | explicit language |
| `--cli` | terminal calculator |
| `--version`, `-V` | print version |
| `--help`, `-h` | help |

Examples:

```text
2 + 3 * 4
2x + 3 = 11
x^2 - 5x + 6 = 0
sqrt(x + 3) = x - 3
(2x + 1)/(x - 3) = 4
x + y = 5; x - y = 1
```

Syntax: `^` or `**` for powers, implicit multiplication (`2x`, `3(x+1)`), unicode `√` and `²`, and decimals converted to exact fractions.

## Project layout

```text
src/main.rs     flags, language choice, Windows console setup
src/cli.rs      terminal calculator with safe colour handling
src/gui.rs      Iced UI, RTL layout, embedded fonts, plots
src/solver/     parser, polynomial factoring, surds, numerics
src/i18n.rs     Persian/English strings
src/mathfmt.rs  typographic math rendering
src/plot.rs     equation plotting
assets/fonts/   Vazirmatn, JetBrains Mono, STIX Two Math
tests/          integration tests
```

The app is fully offline and collects no data.
