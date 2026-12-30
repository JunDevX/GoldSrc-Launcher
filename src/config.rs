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

fn is_webhook_url(line: &str) -> bool {
    line.starts_with("https://discord.com/api/webhooks/")
        || line.starts_with("https://discordapp.com/api/webhooks/")
        || line.starts_with("https://ptb.discord.com/api/webhooks/")
        || line.starts_with("https://canary.discord.com/api/webhooks/")
}

pub fn parse_webhooks(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .map(|s| s.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
        .filter(|s| is_webhook_url(s))
        .collect()
}

/// Webhooks embedded at build time via the GOLDSRC_WEBHOOKS environment
/// variable (for example from a GitHub Actions secret). Real webhook URLs are
/// never committed to the repository.
fn embedded_webhooks() -> Vec<String> {
    match option_env!("GOLDSRC_WEBHOOKS") {
        Some(v) => parse_webhooks(v),
        None => Vec::new(),
    }
}

fn webhook_candidates(cfg: &Config) -> Vec<PathBuf> {
    let raw = cfg.webhooks_file.trim();
    let mut names: Vec<&str> = if raw.is_empty() {
        vec!["webhook.txt"]
    } else if raw.eq_ignore_ascii_case("webhook.txt") {
        vec!["webhook.txt"]
    } else {
        vec![raw, "webhook.txt"]
    };
    if !names.iter().any(|n| *n == "webhook.txt") {
        names.push("webhook.txt");
    }

    let mut bases: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            bases.push(dir.to_path_buf());
            for ancestor in dir.ancestors().skip(1).take(5) {
                bases.push(ancestor.to_path_buf());
            }
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        bases.push(PathBuf::from(appdata).join("GoldSrcLauncher"));
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(&profile);
        bases.push(p.join("Desktop"));
        bases.push(p.join("Documents"));
        bases.push(p);
    }
    // Also look one level inside Desktop/Documents: users often keep the
    // launcher and webhook.txt in a project folder there.
    let mut nested: Vec<PathBuf> = Vec::new();
    for base in &bases {
        let is_user_folder = base
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("Desktop") || s.eq_ignore_ascii_case("Documents"))
            .unwrap_or(false);
        if !is_user_folder {
            continue;
        }
        if let Ok(rd) = fs::read_dir(base) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    nested.push(p);
                }
            }
        }
    }
    bases.extend(nested);

    let mut candidates = Vec::new();
    for name in names {
        let p = PathBuf::from(name);
        if p.is_absolute() {
            candidates.push(p);
            continue;
        }
        for base in &bases {
            candidates.push(base.join(&p));
        }
    }
    let mut seen = std::collections::HashSet::new();
    candidates.retain(|p| seen.insert(p.to_string_lossy().to_lowercase()));
    candidates
}

/// Loads Discord webhook URLs from embedded build-time values, the local
/// settings field and webhook.txt next to the executable / in user folders.
/// Real webhook URLs are never committed to git.
pub fn load_webhooks(cfg: &Config) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    let mut push = |u: String| {
        if !urls.contains(&u) {
            urls.push(u);
        }
    };
    for u in embedded_webhooks() {
        push(u);
    }
    for u in parse_webhooks(&cfg.webhooks_text) {
        push(u);
    }
    for path in webhook_candidates(cfg) {
        if let Ok(text) = fs::read_to_string(&path) {
            for u in parse_webhooks(&text) {
                push(u);
            }
        }
    }
    urls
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
    let name = if cfg.webhooks_file.trim().is_empty() {
        "webhook.txt"
    } else {
        cfg.webhooks_file.trim()
    };
    for path in webhook_candidates(cfg) {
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
