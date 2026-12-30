use crate::model::Config;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config_dir: PathBuf,
    pub config_file: PathBuf,
    pub default_screenshot_dir: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Self {
        let appdata = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let config_dir = appdata.join("GoldSrcLauncher");
        let config_file = config_dir.join("config.json");

        let userprofile = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let default_screenshot_dir = userprofile.join("Pictures").join("GoldSrc Launcher");

        let _ = fs::create_dir_all(&config_dir);
        Self {
            config_dir,
            config_file,
            default_screenshot_dir,
        }
    }

    pub fn screenshot_dir(&self, cfg: &Config) -> PathBuf {
        let raw = cfg.screenshot_dir.trim();
        if raw.is_empty() {
            self.default_screenshot_dir.clone()
        } else {
            PathBuf::from(raw)
        }
    }
}

pub fn load_config(paths: &AppPaths) -> Config {
    let mut cfg = match fs::read_to_string(&paths.config_file) {
        Ok(text) => serde_json::from_str::<Config>(&text).unwrap_or_default(),
        Err(_) => Config::default(),
    };
    if cfg.screenshot_dir.trim().is_empty() {
        cfg.screenshot_dir = paths.default_screenshot_dir.display().to_string();
    }
    cfg
}

pub fn save_config(paths: &AppPaths, cfg: &Config) -> Result<(), String> {
    fs::create_dir_all(&paths.config_dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = paths.config_file.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &paths.config_file).map_err(|e| e.to_string())
}

/// Loads Discord webhook URLs from webhook.txt. The file is deliberately kept
/// out of git and is looked up next to the executable, in the working folder
/// and in parent folders (useful during development).
pub fn load_webhooks(cfg: &Config) -> Vec<String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let raw = cfg.webhooks_file.trim();
    let file_names: Vec<&str> = if raw.is_empty() {
        vec!["webhook.txt"]
    } else {
        vec![raw]
    };

    let mut add_relative = |candidates: &mut Vec<PathBuf>, name: &str| {
        let p = PathBuf::from(name);
        if p.is_absolute() {
            candidates.push(p);
            return;
        }
        candidates.push(p.clone());
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join(&p));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(&p));
                for ancestor in dir.ancestors().skip(1).take(5) {
                    candidates.push(ancestor.join(&p));
                }
            }
        }
    };

    for name in &file_names {
        add_relative(&mut candidates, name);
    }
    if !file_names.iter().any(|n| *n == "webhook.txt") {
        add_relative(&mut candidates, "webhook.txt");
    }

    for path in candidates {
        if let Ok(text) = fs::read_to_string(&path) {
            let urls: Vec<String> = text
                .lines()
                .map(|line| line.trim())
                .filter(|line| {
                    line.starts_with("https://discord.com/api/webhooks/")
                        || line.starts_with("https://discordapp.com/api/webhooks/")
                        || line.starts_with("https://ptb.discord.com/api/webhooks/")
                        || line.starts_with("https://canary.discord.com/api/webhooks/")
                })
                .map(|line| line.to_string())
                .collect();
            if !urls.is_empty() {
                return urls;
            }
        }
    }
    Vec::new()
}

pub fn mask_webhook(url: &str) -> String {
    let tail: String = url
        .chars()
        .rev()
        .take(6)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    format!("…{}", tail)
}

/// Finds webhook.txt near the executable for display in the UI.
pub fn webhook_file_display(cfg: &Config) -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let name = if cfg.webhooks_file.trim().is_empty() {
        "webhook.txt"
    } else {
        cfg.webhooks_file.trim()
    };
    let p = PathBuf::from(name);
    if p.is_absolute() {
        candidates.push(p);
    } else {
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join(&p));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(&p));
                for ancestor in dir.ancestors().skip(1).take(4) {
                    candidates.push(ancestor.join(&p));
                }
            }
        }
    }
    for path in candidates {
        if path.is_file() {
            return path.display().to_string();
        }
    }
    name.to_string()
}

#[allow(dead_code)]
pub fn exists(path: &Path) -> bool {
    path.is_file()
}
