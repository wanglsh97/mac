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

### 方式一：GitHub Releases（推荐）

不需要本机安装 Rust。一条命令安装最新正式版：

```bash
curl -fsSL https://raw.githubusercontent.com/wanglsh97/mac/main/install.sh | bash
```

指定版本（标签名）：

```bash
curl -fsSL https://raw.githubusercontent.com/wanglsh97/mac/main/install.sh | bash -s -- v0.1.0
```

默认安装到 `~/.local/bin`。若提示找不到命令，把下面一行加入 `~/.zshrc` 后执行 `source ~/.zshrc`：

```bash
export PATH="$HOME/.local/bin:$PATH"
```

也可以在 [Releases](https://github.com/wanglsh97/mac/releases) 页面手动下载对应架构的 `.tar.gz`（`aarch64-apple-darwin` 或 `x86_64-apple-darwin`），解压后把 `mac` 放到 PATH 中任意目录。

### 方式二：Cargo（从源码）

需已安装 [Rust](https://rustup.rs/)：

```bash
cargo install --git https://github.com/wanglsh97/mac
```

已克隆仓库时：

```bash
cargo install --path .
```

安装到 `~/.cargo/bin`（请确保该目录在 PATH 中）。

### 验证

```bash
mac --help
```

开发时不想安装、只想临时跑一次：

```bash
cargo run -- list
```

## 发布（维护者）

推送符合 `v*` 的 git tag 会触发 GitHub Actions，自动构建 Apple Silicon / Intel 二进制并上传到 GitHub Release：

```bash
# 1. 更新 Cargo.toml 中的 version，提交到 main
# 2. 打标签并推送
git tag v0.1.0
git push origin v0.1.0
```

产物示例：`mac-v0.1.0-aarch64-apple-darwin.tar.gz`、对应 `.sha256`，以及仓库中的 `install.sh`。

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
