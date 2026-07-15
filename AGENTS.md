# AGENTS.md

面向编码 Agent 的仓库说明。人类安装与用法见 [README.zh-CN.md](README.zh-CN.md) / [README.md](README.md)。

## 项目概述

`mac` 是 **仅支持 macOS** 的应用管理 CLI（Rust）。管理 Finder / Launchpad 可见的 `.app` GUI 应用，不做跨平台、不做 TUI。

| 子命令 | 职责 |
| --- | --- |
| `list` | 已安装应用（默认用户域） |
| `running` | 运行中应用 |
| `quit`（别名 `kill`） | 关闭应用 |
| `open` | 启动应用 |

v1 **不做**：`info`、卸载、监控、启动传参（`--args`）、复杂查询 / fuzzy TUI。

## 仓库结构

```
src/
  main.rs       # clap 入口与子命令定义
  installed.rs  # 扫描 .app / Info.plist；list + open 解析
  running.rs    # sysinfo 枚举运行中 .app
  quit.rs       # 优雅退出 / --force
  open.rs       # 调用系统 open
  util.rs       # 名称 / Bundle ID 匹配、用户路径判断
```

依赖：`clap`、`anyhow`、`comfy-table`、`plist`、`sysinfo`、`serde` / `serde_json`。

## 常用命令

```bash
# 安装到 ~/.cargo/bin
cargo install --path .

# 开发时直接跑（-- 后为传给 mac 的参数）
cargo run -- --help
cargo run -- list
cargo run -- running --user
cargo run -- open Calculator
cargo run -- quit Calculator
cargo run -- quit --force Chrome

# 检查
cargo build
cargo clippy
cargo fmt
```

用户安装优先走 GitHub Releases（`install.sh` / Release 资产）。推送 `v*` tag 触发 `.github/workflows/release.yml` 构建并上传。

当前仓库若尚无测试，改动后至少用 `cargo build` + 手工冒烟相关子命令。新增测试时用 `cargo test`。

## 已锁定的产品行为（改前先对齐）

这些是 grilling 确认过的规格，**不要随意改语义**；若要改，先和用户确认。

### 应用范围

- 只认 `.app` GUI bundle；浅层扫描目录 + `Info.plist`。
- 不做 Launch Services / Spotlight 全盘索引；不管纯 CLI / launchd daemon。

### `list`

- 默认：`/Applications` + `~/Applications`。
- `--system` / `--all`：再含系统应用目录。
- 可选名称子串过滤、`--bundle-id` 子串过滤、`--json`。

### `running`

- 默认：所有运行中的 `.app`（含系统）。
- `--user`：仅用户目录路径下的应用。
- 可选名称过滤、`--json`。
- 按顶层 `.app` 聚合 Helper；内存累加；主进程倾向取 bundle 内较小 PID。

### `quit` / `kill`

- 默认：`osascript` → `tell application "Name" to quit`（优雅退出）。
- `--force`：对匹配到的 **单个 PID** 发 `SIGKILL`；不杀整组 helper；无确认；不等待进程消失。
- 目标：显示名（精确 → 部分匹配）/ `--bundle-id`（精确）/ `--pid`。
- 多匹配：报错并列候选，不静默挑一个。
- `--pid` 须能在 `running` 结果中反查为 `.app`；查不到则报错（避免误杀任意进程）。查到后默认仍按应用名优雅退出。

### `open`

- 解析范围始终含用户 + 系统目录（不受 `list` 默认过滤影响）。
- 解析到路径后 `open <path>`；已运行则交给 macOS 默认激活行为。
- v1 不支持向应用传自定义参数。

### 输出与文案

- 终端帮助、表格表头、成功/错误信息：**中文**。
- `--json` 字段名：**稳定英文**（如 `name`、`bundle_id`、`version`、`path`、`pid`、`memory_bytes`）。
- 错误走 stderr + 非零退出码；JSON 成功走 stdout。

### 二进制名

- 命令 / crate 名保持 `mac`，不要擅自重命名。

## 代码约定

- 保持模块边界：扫描 / 运行中枚举 / 退出 / 启动分开；匹配逻辑放 `util.rs`。
- 新选项优先加在对应子命令的 clap 字段 + `*Opts` 结构体，避免在 `main` 里堆业务。
- 错误用 `anyhow`（`bail!` / `with_context`），用户可见错误信息要可操作（例如提示 `mac running`、自动化权限、`--force`）。
- 匹配逻辑与现有一致：名称先精确（忽略大小写）再子串；Bundle ID 用于指定目标时要精确。
- 不要引入未约定的输出格式（YAML 等）；不要加交互式确认（除非用户明确要求）。
- 优雅退出依赖系统 `osascript`；启动依赖系统 `open`——保持这条路径，勿轻易改成纯信号杀进程作为默认行为。

## 安全与副作用

- `quit --force` 会杀进程；本地调试时避免误杀用户正在用的关键应用，或先征得用户同意。
- 不要在文档或示例里诱导强杀 `pid 1` 等系统关键进程。
- 不要提交密钥、证书或个人机器上的绝对路径隐私信息。

## PR / 提交（若用户要求提交时）

- 仅在用户明确要求时创建 commit。
- 说明「为什么」；中英文均可，与仓库近期风格一致。
- 勿改 git config；勿 force push main。
