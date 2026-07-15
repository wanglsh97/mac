use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use comfy_table::{presets::UTF8_FULL_CONDENSED, Table};
use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::installed::read_app_bundle;
use crate::util::{is_user_app_path, name_matches};

#[derive(Clone, Debug, Serialize)]
pub struct RunningApp {
    pub name: String,
    pub bundle_id: String,
    pub pid: u32,
    pub memory_bytes: u64,
    pub path: String,
}

pub struct RunningOpts {
    pub name: Option<String>,
    pub user_only: bool,
    pub json: bool,
}

/// 枚举运行中的 GUI 应用（可执行文件位于 *.app/Contents/MacOS/ 下）
pub fn running_apps() -> Vec<RunningApp> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_memory(),
    );

    // 以顶层 .app bundle 为 key 聚合：Helper 等嵌套 bundle 的进程
    // （如 Foo.app/Contents/Frameworks/Bar.app）归入外层应用
    let mut by_bundle: BTreeMap<String, (Pid, u64, String)> = BTreeMap::new();
    for (pid, process) in system.processes() {
        let Some(exe) = process.exe() else { continue };
        let exe_str = exe.to_string_lossy();
        if !exe_str.contains(".app/Contents/MacOS/") {
            continue;
        }
        let Some(idx) = exe_str.find(".app/") else {
            continue;
        };
        let bundle_path = &exe_str[..idx + 4];
        let app_name = bundle_path
            .rsplit('/')
            .next()
            .unwrap_or(bundle_path)
            .trim_end_matches(".app")
            .to_string();

        let entry = by_bundle.entry(bundle_path.to_string());
        entry
            .and_modify(|(existing_pid, memory, _)| {
                if pid.as_u32() < existing_pid.as_u32() {
                    *existing_pid = *pid;
                }
                *memory += process.memory();
            })
            .or_insert_with(|| (*pid, process.memory(), app_name));
    }

    let mut apps: Vec<_> = by_bundle
        .into_iter()
        .map(|(app_path, (pid, memory_bytes, fallback_name))| {
            let (name, bundle_id) = read_app_bundle(Path::new(&app_path))
                .map(|info| (info.name, info.bundle_id))
                .unwrap_or_else(|| (fallback_name, String::from("-")));
            RunningApp {
                name,
                bundle_id,
                pid: pid.as_u32(),
                memory_bytes,
                path: app_path,
            }
        })
        .collect();
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

fn format_memory(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let mb = bytes as f64 / MB;
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{mb:.1} MB")
    }
}

pub fn run(opts: RunningOpts) -> Result<()> {
    let mut apps = running_apps();

    if opts.user_only {
        apps.retain(|a| is_user_app_path(&a.path));
    }
    if let Some(ref name) = opts.name {
        apps.retain(|a| name_matches(&a.name, name));
    }

    if opts.json {
        println!("{}", serde_json::to_string(&apps)?);
        return Ok(());
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL_CONDENSED);
    table.set_header(["应用名", "Bundle ID", "PID", "内存", "路径"]);
    for app in &apps {
        table.add_row([
            app.name.as_str(),
            app.bundle_id.as_str(),
            &app.pid.to_string(),
            &format_memory(app.memory_bytes),
            app.path.as_str(),
        ]);
    }
    println!("{table}");
    println!("共 {} 个运行中的应用", apps.len());
    Ok(())
}
