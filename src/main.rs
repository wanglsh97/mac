mod installed;
mod open;
mod quit;
mod running;
mod util;

use anyhow::Result;
use clap::{Parser, Subcommand};

use installed::ListOpts;
use open::OpenOpts;
use quit::QuitOpts;
use running::RunningOpts;

/// macOS 应用管理 CLI
#[derive(Parser)]
#[command(name = "mac", version, about = "macOS 应用管理 CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 列出已安装的应用
    List {
        /// 按应用名过滤（子串，不区分大小写）
        name: Option<String>,
        /// 按 Bundle ID 过滤（子串，不区分大小写）
        #[arg(long)]
        bundle_id: Option<String>,
        /// 包含系统应用（同 --all）
        #[arg(long, visible_alias = "all")]
        system: bool,
        /// 以 JSON 输出
        #[arg(long)]
        json: bool,
    },
    /// 列出正在运行的应用
    Running {
        /// 按应用名过滤（子串，不区分大小写）
        name: Option<String>,
        /// 仅显示用户目录下的应用
        #[arg(long)]
        user: bool,
        /// 以 JSON 输出
        #[arg(long)]
        json: bool,
    },
    /// 关闭指定应用（默认优雅退出）
    #[command(visible_alias = "kill")]
    Quit {
        /// 应用名（不区分大小写，支持部分匹配）
        name: Option<String>,
        /// 按 Bundle ID 精确指定
        #[arg(long)]
        bundle_id: Option<String>,
        /// 按 PID 指定（须为已识别的 .app 进程）
        #[arg(long)]
        pid: Option<u32>,
        /// 直接发送 SIGKILL 强制结束
        #[arg(short, long)]
        force: bool,
        /// 以 JSON 输出
        #[arg(long)]
        json: bool,
    },
    /// 启动应用
    Open {
        /// 应用名（不区分大小写，支持部分匹配）
        name: Option<String>,
        /// 按 Bundle ID 精确指定
        #[arg(long)]
        bundle_id: Option<String>,
        /// 以 JSON 输出
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::List {
            name,
            bundle_id,
            system,
            json,
        } => installed::run(ListOpts {
            name,
            bundle_id,
            include_system: system,
            json,
        }),
        Command::Running { name, user, json } => running::run(RunningOpts {
            name,
            user_only: user,
            json,
        }),
        Command::Quit {
            name,
            bundle_id,
            pid,
            force,
            json,
        } => quit::run(QuitOpts {
            name,
            bundle_id,
            pid,
            force,
            json,
        }),
        Command::Open {
            name,
            bundle_id,
            json,
        } => open::run(OpenOpts {
            name,
            bundle_id,
            json,
        }),
    }
}
