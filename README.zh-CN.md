# mac — macOS 应用管理 CLI

[English](README.md) | **简体中文**

用 Rust 编写的 macOS 应用管理命令行工具（仅支持 macOS）。

## 功能

| 命令 | 说明 |
| --- | --- |
| `mac list` | 列出已安装应用（默认用户目录；`--system` / `--all` 含系统应用） |
| `mac running` | 列出运行中应用（`--user` 仅用户目录） |
| `mac quit <应用名>` | 关闭应用，默认优雅退出（等同 Cmd+Q）；别名 `kill` |
| `mac quit <应用名> --force` | 发送 SIGKILL 强制结束 |
| `mac open <应用名>` | 启动应用（已在运行则激活到前台） |

均支持 `--json`。关闭 / 启动可用 `--bundle-id`；关闭还可用 `--pid`。

## 安装

需已安装 [Rust](https://rustup.rs/)（提供 `cargo`）。

在仓库根目录执行：

```bash
cargo install --path .
```

会把 `mac` 安装到 `~/.cargo/bin`。若终端里找不到命令，把下面这一行加进 shell 配置（如 `~/.zshrc`）：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

然后重新打开终端，或执行 `source ~/.zshrc`。

验证：

```bash
mac --help
```

开发时不想安装、只想临时跑一次：

```bash
cargo run -- list
```

## 使用示例

```bash
# 查看已安装应用
mac list
mac list --all
mac list Safari

# 查看运行中的应用
mac running
mac running --user

# 启动
mac open Calculator
mac open --bundle-id com.apple.Safari

# 优雅退出 / 强制结束
mac quit safari
mac quit safari --force

# JSON 输出
mac list --json
mac running --json
```

应用名不区分大小写，支持部分匹配；匹配到多个时会列出候选，需换用更精确的名称或 `--bundle-id`。

## 实现说明

- **已安装应用**：扫描 `/Applications`、`~/Applications`（以及 `--system` / `--all` 时的系统应用目录）下的 `.app`，解析 `Contents/Info.plist`。
- **运行中应用**：通过 `sysinfo` 枚举进程，筛选可执行文件位于 `*.app/Contents/MacOS/` 下的进程，并将 Helper 子进程归并到外层应用统计内存。
- **关闭应用**：默认通过 `osascript` 发送 AppleScript `quit`；`--force` 时对匹配 PID 发送 SIGKILL。
- **启动应用**：解析到 `.app` 路径后调用系统 `open`。
