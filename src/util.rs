use anyhow::{bail, Result};

/// 按显示名查找唯一应用：先精确匹配（忽略大小写），再子串匹配。
pub fn find_unique_by_name<'a, T>(
    items: &'a [T],
    name: &str,
    get_name: impl Fn(&T) -> &str,
    not_found: impl FnOnce() -> String,
) -> Result<&'a T> {
    let query = name.to_lowercase();

    if let Some(item) = items
        .iter()
        .find(|item| get_name(item).to_lowercase() == query)
    {
        return Ok(item);
    }

    let matches: Vec<_> = items
        .iter()
        .filter(|item| get_name(item).to_lowercase().contains(&query))
        .collect();

    match matches.as_slice() {
        [] => bail!("{}", not_found()),
        [single] => Ok(single),
        multiple => {
            let names: Vec<_> = multiple.iter().map(|item| get_name(item)).collect();
            bail!(
                "\"{name}\" 匹配到多个应用：{}。请使用更精确的名称或 --bundle-id",
                names.join("、")
            )
        }
    }
}

/// Bundle ID 精确匹配（忽略大小写）。
pub fn find_unique_by_bundle_id<'a, T>(
    items: &'a [T],
    bundle_id: &str,
    get_bundle_id: impl Fn(&T) -> &str,
    not_found: impl FnOnce() -> String,
) -> Result<&'a T> {
    let query = bundle_id.to_lowercase();
    let matches: Vec<_> = items
        .iter()
        .filter(|item| get_bundle_id(item).to_lowercase() == query)
        .collect();

    match matches.as_slice() {
        [] => bail!("{}", not_found()),
        [single] => Ok(single),
        multiple => {
            let names: Vec<_> = multiple
                .iter()
                .map(|item| get_bundle_id(item))
                .collect();
            bail!(
                "Bundle ID \"{bundle_id}\" 匹配到多个应用：{}",
                names.join("、")
            )
        }
    }
}

pub fn name_matches(app_name: &str, query: &str) -> bool {
    app_name.to_lowercase().contains(&query.to_lowercase())
}

pub fn is_user_app_path(path: &str) -> bool {
    if let Some(home) = std::env::var_os("HOME") {
        let user_apps = std::path::Path::new(&home).join("Applications");
        let prefix = format!("{}/", user_apps.to_string_lossy());
        if path.starts_with(&prefix) || path == user_apps.to_string_lossy() {
            return true;
        }
    }
    path.starts_with("/Applications/")
}
