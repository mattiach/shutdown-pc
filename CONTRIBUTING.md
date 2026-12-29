# Contributing to Shutdown Timer

Issues and pull requests are welcome. The whole app is in [`src/main.rs`](src/main.rs).

## Requirements

- Windows 10 or 11 x64.
- Rust stable with the MSVC toolchain (edition 2024, so 1.85 or later): `winget install Rustlang.Rustup`.
- Only for the installers: [NSIS](https://nsis.sourceforge.io) for the setup exe and WiX 5 for the MSI.

```powershell
winget install NSIS.NSIS
winget install Microsoft.DotNet.SDK.8                 # WiX 5 is a .NET tool
dotnet tool install --global wix --version 5.0.2
```

Restart the terminal after installing.

## Project structure

```
assets/      icon (.ico embedded in the exe and used by the installers, .png for the window)
installer/   installer.nsi (setup exe, NSIS) and shutdown-timer.wxs (MSI, WiX 5)
preview/     README images and the script that renders them
scripts/     release.ps1, builds every release file
src/         application source
build.rs     embeds the icon into the exe
```

All build outputs go to `target\` (ignored by git).

## Build and run

| Command                                                   | What it does                                        |
| --------------------------------------------------------- | --------------------------------------------------- |
| `cargo run`                                               | Debug build, with a console window for logs         |
| `cargo build --release`                                   | `target\release\shutdown-timer.exe` (portable)      |
| `powershell -ExecutionPolicy Bypass -File scripts\release.ps1` | Release build plus both installers in `target\dist` |

`release.ps1` takes the version from `Cargo.toml` and produces:

| File                                    | What it is                                  |
| --------------------------------------- | ------------------------------------------- |
| `shutdown-timer-<version>-portable.exe` | The exe alone, runs from anywhere           |
| `shutdown-timer-<version>-setup.exe`    | NSIS installer, with Start menu shortcut and uninstaller |
| `shutdown-timer-<version>-x64.msi`      | Same install as an MSI, for deployment tools |

The app also displays this version in its footer; Cargo supplies it from `Cargo.toml` at build time.

Set `MAKENSIS` if NSIS is not in `C:\Program Files (x86)\NSIS`.

## Checks before a pull request

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The shutdown itself is not tested: `cargo test` covers the timer, the formatting and the arguments of the
shutdown command, but never runs `shutdown.exe`. To try the full flow, set a 1 minute timer and save your work first.

## New version

1. Bump the version (`Cargo.toml` and `Cargo.lock`), then commit and push:

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts\release.ps1 -Version 1.0.1
   git add . ; git commit -m "chore: release v1.0.1" ; git push
   ```

2. Tag that commit and push the tag:

   ```powershell
   git tag v1.0.1
   git push origin v1.0.1
   ```

The [release workflow](.github/workflows/release.yml) checks that the tag matches `Cargo.toml`, runs the
tests, builds the three files with `scripts\release.ps1` and publishes them as a GitHub release.

If the interface changed, update the README images too: see [preview/README.md](preview/README.md).
