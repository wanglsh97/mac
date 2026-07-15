# mac — macOS app CLI

**English** | [简体中文](README.zh-CN.md)

A Rust CLI for managing macOS applications. macOS only.

## Features

| Command | Description |
| --- | --- |
| `mac list` | List installed apps (user dirs by default; `--system` / `--all` includes system apps) |
| `mac running` | List running apps (`--user` for user-dir apps only) |
| `mac quit <app-name>` | Quit gracefully (like Cmd+Q); alias: `kill` |
| `mac quit <app-name> --force` | Force-kill with SIGKILL |
| `mac open <app-name>` | Launch an app (activates if already running) |

All commands support `--json`. Quit/open accept `--bundle-id`; quit also accepts `--pid`.

## Install

### Option 1: GitHub Releases (recommended)

No Rust toolchain required. Install the latest release:

```bash
curl -fsSL https://raw.githubusercontent.com/wanglsh97/mac/main/install.sh | bash
```

Install a specific tag:

```bash
curl -fsSL https://raw.githubusercontent.com/wanglsh97/mac/main/install.sh | bash -s -- v0.1.0
```

The binary is installed to `~/.local/bin` by default. If the command is not found, add this to `~/.zshrc` and run `source ~/.zshrc`:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

You can also download the `.tar.gz` for your CPU (`aarch64-apple-darwin` or `x86_64-apple-darwin`) from the [Releases](https://github.com/wanglsh97/mac/releases) page and place `mac` somewhere on your `PATH`.

### Option 2: Cargo (from source)

Requires [Rust](https://rustup.rs/):

```bash
cargo install --git https://github.com/wanglsh97/mac
```

From a local clone:

```bash
cargo install --path .
```

This installs into `~/.cargo/bin` (ensure that directory is on your `PATH`).

### Verify

```bash
mac --help
```

For one-off runs during development (without installing):

```bash
cargo run -- list
```

## Releasing (maintainers)

Pushing a `v*` git tag triggers GitHub Actions to build Apple Silicon and Intel binaries and attach them to a GitHub Release:

```bash
# 1. Bump version in Cargo.toml and merge to main
# 2. Tag and push
git tag v0.1.0
git push origin v0.1.0
```

Artifacts look like `mac-v0.1.0-aarch64-apple-darwin.tar.gz` (plus `.sha256`) and the repo’s `install.sh`.

## Usage

```bash
# Installed apps
mac list
mac list --all
mac list Safari

# Running apps
mac running
mac running --user

# Launch
mac open Calculator
mac open --bundle-id com.apple.Safari

# Quit / force-kill
mac quit safari
mac quit safari --force

# JSON
mac list --json
mac running --json
```

App names are case-insensitive and support partial matching. If multiple apps match, candidates are listed and a more specific name or `--bundle-id` is required.

## Implementation Notes

- **Installed apps**: scans `.app` bundles under `/Applications` and `~/Applications` (plus system app dirs with `--system` / `--all`), parsing `Contents/Info.plist`.
- **Running apps**: enumerates processes via `sysinfo`, keeps those under `*.app/Contents/MacOS/`, and folds helper processes into the outer app for memory totals.
- **Quit**: sends an AppleScript `quit` via `osascript` by default; `--force` sends SIGKILL to the matched PID.
- **Open**: resolves the `.app` path, then calls the system `open` command.
