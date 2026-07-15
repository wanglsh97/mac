use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Serialize;
use sysinfo::{Pid, Signal, System};

use crate::running::{running_apps, RunningApp};
use crate::util::{find_unique_by_bundle_id, find_unique_by_name};

pub struct QuitOpts {
    pub name: Option<String>,
    pub bundle_id: Option<String>,
    pub pid: Option<u32>,
    pub force: bool,
    pub json: bool,
}

#[derive(Serialize)]
struct QuitResult {
    ok: bool,
    name: String,
    pid: u32,
    force: bool,
}

pub fn run(opts: QuitOpts) -> Result<()> {
    if opts.name.is_none() && opts.bundle_id.is_none() && opts.pid.is_none() {
        bail!("请指定应用名、--bundle-id 或 --pid");
    }

    let apps = running_apps();
    let target = resolve_target(&apps, &opts)?;

    if opts.force {
        force_kill(Pid::from_u32(target.pid))?;
        emit(
            opts.json,
            &target.name,
            target.pid,
            true,
            &format!("已强制结束 {}（PID {}）", target.name, target.pid),
        )?;
    } else {
        graceful_quit(&target.name)?;
        emit(
            opts.json,
            &target.name,
            target.pid,
            false,
            &format!("已请求 {} 退出", target.name),
        )?;
    }
    Ok(())
}

fn resolve_target<'a>(apps: &'a [RunningApp], opts: &QuitOpts) -> Result<&'a RunningApp> {
    if let Some(pid) = opts.pid {
        return apps.iter().find(|a| a.pid == pid).ok_or_else(|| {
            anyhow::anyhow!(
                "PID {pid} 不是正在运行的 .app 应用进程。可用 `mac running` 查看；若仍要强杀请确认目标后使用系统 kill"
            )
        });
    }

    if let Some(ref bundle_id) = opts.bundle_id {
        return find_unique_by_bundle_id(
            apps,
            bundle_id,
            |a| a.bundle_id.as_str(),
            || {
                format!(
                    "没有找到 Bundle ID 为 \"{bundle_id}\" 的运行中应用，可用 `mac running` 查看"
                )
            },
        );
    }

    let name = opts.name.as_deref().unwrap();
    find_unique_by_name(
        apps,
        name,
        |a| a.name.as_str(),
        || format!("没有找到正在运行的应用 \"{name}\"，可用 `mac running` 查看运行中的应用"),
    )
}

fn emit(json: bool, name: &str, pid: u32, force: bool, human: &str) -> Result<()> {
    if json {
        let result = QuitResult {
            ok: true,
            name: name.to_string(),
            pid,
            force,
        };
        println!("{}", serde_json::to_string(&result)?);
    } else {
        println!("{human}");
    }
    Ok(())
}

/// 通过 AppleScript 触发优雅退出（等同 Cmd+Q）
fn graceful_quit(app_name: &str) -> Result<()> {
    let script = format!(
        "tell application \"{}\" to quit",
        app_name.replace('"', "\\\"")
    );
    let output = Command::new("osascript")
        .args(["-e", &script])
        .output()
        .context("无法执行 osascript")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        bail!(
            "退出请求失败：{stderr}。若缺少自动化权限，请在「系统设置 → 隐私与安全性 → 自动化」中允许；也可改用 --force 强制结束"
        );
    }
    Ok(())
}

fn force_kill(pid: Pid) -> Result<()> {
    let system = System::new_all();
    let process = system
        .process(pid)
        .with_context(|| format!("进程 {pid} 已不存在"))?;
    let killed = process
        .kill_with(Signal::Kill)
        .unwrap_or_else(|| process.kill());
    if !killed {
        bail!("发送 SIGKILL 失败（PID {pid}），可能权限不足");
    }
    Ok(())
}
