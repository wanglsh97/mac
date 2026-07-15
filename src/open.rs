use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Serialize;

use crate::installed::resolve_installed;

pub struct OpenOpts {
    pub name: Option<String>,
    pub bundle_id: Option<String>,
    pub json: bool,
}

#[derive(Serialize)]
struct OpenResult {
    ok: bool,
    name: String,
    bundle_id: String,
    path: String,
}

pub fn run(opts: OpenOpts) -> Result<()> {
    if opts.name.is_none() && opts.bundle_id.is_none() {
        bail!("请指定应用名或 --bundle-id");
    }

    let app = resolve_installed(opts.name.as_deref(), opts.bundle_id.as_deref())?;
    let path = app.path.display().to_string();

    let status = Command::new("open")
        .arg(&path)
        .status()
        .context("无法执行 open")?;
    if !status.success() {
        bail!("启动失败：open 返回非零状态（{}）", path);
    }

    if opts.json {
        let result = OpenResult {
            ok: true,
            name: app.name.clone(),
            bundle_id: app.bundle_id.clone(),
            path,
        };
        println!("{}", serde_json::to_string(&result)?);
    } else {
        println!("已启动 {}", app.name);
    }
    Ok(())
}
