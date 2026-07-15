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

Requires [Rust](https://rustup.rs/) (`cargo`).

From the repo root:

```bash
cargo install --path .
```

This installs `mac` into `~/.cargo/bin`. If the command is not found, add this to your shell config (e.g. `~/.zshrc`):

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Then reopen the terminal, or run `source ~/.zshrc`.

Verify:

```bash
mac --help
```

For one-off runs during development (without installing):

```bash
cargo run -- list
```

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
