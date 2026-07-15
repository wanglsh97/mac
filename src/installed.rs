use std::path::{Path, PathBuf};

use anyhow::Result;
use comfy_table::{presets::UTF8_FULL_CONDENSED, Table};
use plist::Value;
use serde::Serialize;

use crate::util::{find_unique_by_bundle_id, find_unique_by_name, name_matches};

#[derive(Clone, Debug, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub bundle_id: String,
    pub version: String,
    pub path: PathBuf,
}

pub struct ListOpts {
    pub name: Option<String>,
    pub bundle_id: Option<String>,
    pub include_system: bool,
    pub json: bool,
}

/// 扫描 .app bundle。`include_system` 为 false 时仅用户域。
pub fn installed_apps(include_system: bool) -> Vec<AppInfo> {
    let mut dirs = vec![PathBuf::from("/Applications")];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(Path::new(&home).join("Applications"));
    }
    if include_system {
        dirs.push(PathBuf::from("/System/Applications"));
        dirs.push(PathBuf::from("/System/Applications/Utilities"));
    }

    let mut apps = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "app") {
                if let Some(app) = read_app_bundle(&path) {
                    apps.push(app);
                }
            }
        }
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

pub fn read_app_bundle(path: &Path) -> Option<AppInfo> {
    let plist_path = path.join("Contents/Info.plist");
    let fallback_name = path.file_stem()?.to_string_lossy().into_owned();

    let Ok(value) = Value::from_file(&plist_path) else {
        return Some(AppInfo {
            name: fallback_name,
            bundle_id: String::from("-"),
            version: String::from("-"),
            path: path.to_path_buf(),
        });
    };
    let dict = value.as_dictionary()?;
    let get = |key: &str| {
        dict.get(key)
            .and_then(Value::as_string)
            .map(str::to_owned)
    };

    Some(AppInfo {
        name: get("CFBundleDisplayName")
            .or_else(|| get("CFBundleName"))
            .unwrap_or(fallback_name),
        bundle_id: get("CFBundleIdentifier").unwrap_or_else(|| "-".into()),
        version: get("CFBundleShortVersionString")
            .or_else(|| get("CFBundleVersion"))
            .unwrap_or_else(|| "-".into()),
        path: path.to_path_buf(),
    })
}

/// 在用户 + 系统目录中按名称或 Bundle ID 解析唯一已安装应用（供 `open` 使用）。
pub fn resolve_installed(
    name: Option<&str>,
    bundle_id: Option<&str>,
) -> Result<AppInfo> {
    use anyhow::bail;

    let apps = installed_apps(true);

    if let Some(bundle_id) = bundle_id {
        return find_unique_by_bundle_id(
            &apps,
            bundle_id,
            |a| a.bundle_id.as_str(),
            || {
                format!(
                    "没有找到 Bundle ID 为 \"{bundle_id}\" 的已安装应用，可用 `mac list --all` 查看"
                )
            },
        )
        .cloned();
    }

    let Some(name) = name else {
        bail!("请指定应用名或 --bundle-id");
    };
    find_unique_by_name(
        &apps,
        name,
        |a| a.name.as_str(),
        || format!("没有找到已安装的应用 \"{name}\"，可用 `mac list --all` 查看"),
    )
    .cloned()
}

pub fn run(opts: ListOpts) -> Result<()> {
    let mut apps = installed_apps(opts.include_system);

    if let Some(ref name) = opts.name {
        apps.retain(|a| name_matches(&a.name, name));
    }
    if let Some(ref bundle_id) = opts.bundle_id {
        let query = bundle_id.to_lowercase();
        apps.retain(|a| a.bundle_id.to_lowercase().contains(&query));
    }

    if opts.json {
        println!("{}", serde_json::to_string(&apps)?);
        return Ok(());
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL_CONDENSED);
    table.set_header(["应用名", "Bundle ID", "版本", "路径"]);
    for app in &apps {
        table.add_row([
            app.name.as_str(),
            app.bundle_id.as_str(),
            app.version.as_str(),
            &app.path.display().to_string(),
        ]);
    }
    println!("{table}");
    println!("共 {} 个应用", apps.len());
    Ok(())
}
