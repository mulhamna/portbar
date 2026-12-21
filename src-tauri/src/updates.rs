use semver::Version;
use std::{path::Path, process::Command, time::Duration};

#[tauri::command]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn newer(tag: &str, current: &str) -> Result<Option<String>, String> {
    let parse = |s: &str| Version::parse(s.trim_start_matches('v')).map_err(|e| e.to_string());
    let latest = parse(tag)?;
    Ok((latest > parse(current)?).then(|| latest.to_string()))
}

#[tauri::command]
pub async fn check_update() -> Result<Option<String>, String> {
    super::blocking(|| {
        let body: serde_json::Value =
            ureq::get("https://api.github.com/repos/mulhamna/portbar/releases/latest")
                .header("User-Agent", "PortBar")
                .config()
                .timeout_global(Some(Duration::from_secs(10)))
                .build()
                .call()
                .and_then(|mut response| response.body_mut().read_json())
                .map_err(|e| e.to_string())?;
        newer(
            body["tag_name"].as_str().ok_or("Missing release tag")?,
            version(),
        )
    })
    .await
}

#[tauri::command]
pub fn open_release() -> Result<(), String> {
    tauri_plugin_opener::open_url(
        "https://github.com/mulhamna/portbar/releases/latest",
        None::<&str>,
    )
    .map_err(|e| e.to_string())
}

fn brew() -> Option<&'static str> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    ["/opt/homebrew", "/usr/local"].into_iter().find(|root| {
        Path::new(root).join("bin/brew").is_file()
            && Path::new(root).join("Caskroom/portbar").is_dir()
    })
}

#[tauri::command]
pub fn brew_available() -> bool {
    brew().is_some()
}

#[tauri::command]
pub async fn upgrade(app: tauri::AppHandle) -> Result<(), String> {
    super::blocking(|| {
        let root = brew().ok_or("Install PortBar through Homebrew to use this option.")?;
        for args in [&["update"][..], &["upgrade", "--cask", "portbar"]] {
            let status = Command::new(Path::new(root).join("bin/brew"))
                .args(args)
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err(format!("brew {} failed ({status})", args.join(" ")));
            }
        }
        Ok(())
    })
    .await?;
    app.request_restart();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_release_tags_numerically() {
        assert_eq!(
            newer("v3.10.0", "3.9.0").unwrap().as_deref(),
            Some("3.10.0")
        );
        assert_eq!(newer("3.4.0", "3.4.0").unwrap(), None);
        assert!(newer("not-a-tag", "3.4.0").is_err());
    }
}
