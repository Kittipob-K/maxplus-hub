use anyhow::Result;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub enum LaunchTarget {
    Cli,
    Desktop,
}

/// Path where the raw API key is written for opencode's `{file:...}` substitution.
/// Uses `~/.config/maxplus-hub/apikey` (no spaces, cross-platform predictable).
fn apikey_file_path() -> PathBuf {
    dirs::home_dir()
        .expect("no home dir")
        .join(".config")
        .join("maxplus-hub")
        .join("apikey")
}

fn write_apikey_file(api_key: &str) -> Result<()> {
    let path = apikey_file_path();
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(&path, api_key)?;
    Ok(())
}

/// Remove the apikey file if it exists (called on config reset).
pub fn clear_apikey_file() {
    let path = apikey_file_path();
    let _ = std::fs::remove_file(path);
}

/// Create or update `opencode.json` in `cwd` with the MaxPlus provider block
/// and set the default model to `maxplus/<model_id>`.
///
/// If `opencode.json` already exists it is merged (providers.maxplus and model
/// are overwritten; everything else is preserved).  If only `opencode.jsonc`
/// exists we write `opencode.json` alongside it — OpenCode merges both.
pub fn write_project_config(cwd: &Path, model_id: &str, model_name: &str) -> Result<()> {
    let json_path = cwd.join("opencode.json");

    let mut config: Value = if json_path.exists() {
        let raw = std::fs::read_to_string(&json_path)?;
        serde_json::from_str(&raw)
            .unwrap_or_else(|_| json!({ "$schema": "https://opencode.ai/config.json" }))
    } else {
        json!({ "$schema": "https://opencode.ai/config.json" })
    };

    let display = if model_name.is_empty() {
        model_id.to_string()
    } else {
        model_name.to_string()
    };

    let provider_entry = json!({
        "name": "MaxPlus",
        "package": "@opencode/ai/providers/openai-compatible",
        "settings": {
            "baseURL": "https://api.maxplus-ai.cc/v1",
            "apiKey": "{file:~/.config/maxplus-hub/apikey}"
        },
        "models": {
            model_id: { "name": display }
        }
    });

    let obj = config
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("opencode.json root is not a JSON object"))?;

    let providers = obj.entry("providers").or_insert_with(|| json!({}));
    if let Some(p) = providers.as_object_mut() {
        p.insert("maxplus".to_string(), provider_entry);
    }
    obj.insert(
        "model".to_string(),
        json!(format!("maxplus/{}", model_id)),
    );

    let pretty = serde_json::to_string_pretty(&config)?;
    std::fs::write(&json_path, format!("{}\n", pretty))?;
    Ok(())
}

/// Spawn the requested OpenCode target.  The terminal must be restored before
/// calling this; the function does not return on success (process exits).
pub fn launch(target: &LaunchTarget, cwd: &Path, api_key: &str) -> Result<()> {
    write_apikey_file(api_key)?;
    match target {
        LaunchTarget::Cli => launch_cli(cwd, api_key),
        LaunchTarget::Desktop => launch_desktop(cwd),
    }
}

fn launch_cli(cwd: &Path, api_key: &str) -> Result<()> {
    use std::os::unix::process::CommandExt;
    let err = std::process::Command::new("opencode")
        .arg("--standalone")
        .arg(cwd)
        .env("MAXPLUS_API_KEY", api_key)
        .exec(); // replaces this process; only returns on error
    Err(anyhow::anyhow!(
        "Failed to exec opencode: {err}\n\n\
         Is opencode installed?  Run:  npm install -g opencode-ai"
    ))
}

#[cfg(target_os = "macos")]
fn launch_desktop(cwd: &Path) -> Result<()> {
    std::process::Command::new("open")
        .args(["-a", "OpenCode"])
        .arg(cwd)
        .spawn()
        .map_err(|e| {
            anyhow::anyhow!(
                "Failed to launch OpenCode: {e}\n\n\
                 Is it installed?  Run:  brew install --cask opencode-desktop"
            )
        })?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn launch_desktop(cwd: &Path) -> Result<()> {
    std::process::Command::new("opencode-desktop")
        .arg(cwd)
        .spawn()
        .map_err(|e| {
            anyhow::anyhow!(
                "Failed to launch opencode-desktop: {e}\n\n\
                 Install OpenCode Desktop from https://opencode.ai/desktop"
            )
        })?;
    Ok(())
}
