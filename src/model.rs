use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const APP_NAME: &str = "GoldSrc Launcher";
pub const APP_VERSION: &str = "0.2";
pub const WEBHOOK_PREFIX: &str = "https://discord.com/api/webhooks/";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum GameKind {
    Cs16,
    CsGo,
    Cs2,
}

impl Default for GameKind {
    fn default() -> Self {
        GameKind::Cs2
    }
}

impl GameKind {
    pub fn label(self) -> &'static str {
        match self {
            GameKind::Cs16 => "CS 1.6",
            GameKind::CsGo => "CS:GO",
            GameKind::Cs2 => "CS2",
        }
    }

    pub fn full_label(self) -> &'static str {
        match self {
            GameKind::Cs16 => "Counter-Strike 1.6",
            GameKind::CsGo => "Counter-Strike: Global Offensive",
            GameKind::Cs2 => "Counter-Strike 2",
        }
    }

    pub fn file_tag(self) -> &'static str {
        match self {
            GameKind::Cs16 => "CS16",
            GameKind::CsGo => "CSGO",
            GameKind::Cs2 => "CS2",
        }
    }

    pub fn exe_names(self) -> &'static [&'static str] {
        match self {
            GameKind::Cs16 => &["cs.exe", "hl.exe", "cstrike.exe", "cs16.exe"],
            GameKind::CsGo => &["csgo.exe"],
            GameKind::Cs2 => &["cs2.exe"],
        }
    }

    pub fn from_file_tag(tag: &str) -> Option<Self> {
        match tag {
            "CS16" => Some(GameKind::Cs16),
            "CSGO" => Some(GameKind::CsGo),
            "CS2" => Some(GameKind::Cs2),
            _ => None,
        }
    }

    pub fn detect_from_exe(path: &str) -> Option<Self> {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with("cs2.exe") {
            Some(GameKind::Cs2)
        } else if lower.ends_with("csgo.exe") {
            Some(GameKind::CsGo)
        } else if lower.ends_with("hl.exe")
            || lower.ends_with("cstrike.exe")
            || lower.ends_with("cs.exe")
            || lower.ends_with("cs16.exe")
        {
            Some(GameKind::Cs16)
        } else {
            None
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Filters {
    pub any_kill: bool,
    pub headshot: bool,
    pub in_jump: bool,
    pub running: bool,
    pub crouching: bool,
    pub wallbang: bool,
    pub noscope: bool,
    pub through_smoke: bool,
    pub flashed: bool,
    pub long_range: bool,
    pub knife: bool,
    pub zeus: bool,
    pub first_blood: bool,
    pub multi_kill: bool,
    pub ace: bool,
    pub clutch: bool,
    pub collateral: bool,
    pub post_plant: bool,
    pub defuse_kill: bool,
    pub pistol_round: bool,
    pub eco_kill: bool,
    pub sniper_kill: bool,
    pub smg_kill: bool,
    pub rifle_kill: bool,
    pub shotgun_kill: bool,
    pub lmg_kill: bool,
    pub grenade_kill: bool,
    pub revenge: bool,

    /// Enabled weapon ids. Empty means "all weapons".
    #[serde(default)]
    pub weapons: Vec<String>,

    /// How often the screen killfeed watcher may trigger.
    #[serde(default = "default_cooldown")]
    pub cooldown_ms: u32,
    /// Screen killfeed detection sensitivity, 0.1..=1.0.
    #[serde(default = "default_sensitivity")]
    pub sensitivity: f32,
    /// Delay before taking the screenshot after a kill was detected.
    #[serde(default)]
    pub delay_ms: u32,
    /// Killfeed region of interest in percent of the game client area.
    #[serde(default = "default_region_x")]
    pub region_x: f32,
    #[serde(default = "default_region_y")]
    pub region_y: f32,
    #[serde(default = "default_region_w")]
    pub region_w: f32,
    #[serde(default = "default_region_h")]
    pub region_h: f32,

    #[serde(default)]
    pub discord_send: bool,

    /// Experimental brightness-based killfeed detector. Off by default.
    #[serde(default)]
    pub screen_detect: bool,
}

fn default_cooldown() -> u32 {
    1500
}
fn default_sensitivity() -> f32 {
    0.55
}
fn default_region_x() -> f32 {
    55.0
}
fn default_region_y() -> f32 {
    3.0
}
fn default_region_w() -> f32 {
    40.0
}
fn default_region_h() -> f32 {
    30.0
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            any_kill: true,
            headshot: true,
            in_jump: false,
            running: false,
            crouching: false,
            wallbang: false,
            noscope: false,
            through_smoke: false,
            flashed: false,
            long_range: false,
            knife: true,
            zeus: true,
            first_blood: false,
            multi_kill: false,
            ace: true,
            clutch: false,
            collateral: false,
            post_plant: false,
            defuse_kill: false,
            pistol_round: false,
            eco_kill: false,
            sniper_kill: false,
            smg_kill: false,
            rifle_kill: false,
            shotgun_kill: false,
            lmg_kill: false,
            grenade_kill: false,
            revenge: false,
            weapons: Vec::new(),
            cooldown_ms: default_cooldown(),
            sensitivity: default_sensitivity(),
            delay_ms: 0,
            region_x: default_region_x(),
            region_y: default_region_y(),
            region_w: default_region_w(),
            region_h: default_region_h(),
            discord_send: false,
            screen_detect: false,
        }
    }
}

macro_rules! filter_flag_methods {
    ($( $field:ident => $key:literal ),* $(,)?) => {
        pub fn flag(&self, key: &str) -> bool {
            match key {
                $( $key => self.$field, )*
                _ => false,
            }
        }

        pub fn flag_mut(&mut self, key: &str) -> Option<&mut bool> {
            match key {
                $( $key => Some(&mut self.$field), )*
                _ => None,
            }
        }
    };
}

impl Filters {
    filter_flag_methods!(
        any_kill => "any_kill",
        headshot => "headshot",
        in_jump => "in_jump",
        running => "running",
        crouching => "crouching",
        wallbang => "wallbang",
        noscope => "noscope",
        through_smoke => "through_smoke",
        flashed => "flashed",
        long_range => "long_range",
        knife => "knife",
        zeus => "zeus",
        first_blood => "first_blood",
        multi_kill => "multi_kill",
        ace => "ace",
        clutch => "clutch",
        collateral => "collateral",
        post_plant => "post_plant",
        defuse_kill => "defuse_kill",
        pistol_round => "pistol_round",
        eco_kill => "eco_kill",
        sniper_kill => "sniper_kill",
        smg_kill => "smg_kill",
        rifle_kill => "rifle_kill",
        shotgun_kill => "shotgun_kill",
        lmg_kill => "lmg_kill",
        grenade_kill => "grenade_kill",
        revenge => "revenge",
    );

    /// Returns true when a detected kill event matches the enabled conditions.
    pub fn matches(&self, flags: &HashSet<String>, weapon: Option<&str>) -> bool {
        if self.any_kill && flags.contains("any_kill") {
            return true;
        }
        for (key, _) in KILL_FLAGS {
            if *key == "any_kill" {
                continue;
            }
            if self.flag(key) && flags.contains(*key) {
                return true;
            }
        }
        if let Some(w) = weapon {
            let canon = canonical_weapon(w);
            if !self.weapons.is_empty()
                && self
                    .weapons
                    .iter()
                    .any(|enabled| canonical_weapon(enabled) == canon)
            {
                return true;
            }
        }
        false
    }
}

/// All kill conditions shown in the settings screen.
pub const KILL_FLAGS: &[(&str, &str)] = &[
    ("any_kill", "Любое убийство"),
    ("headshot", "В голову (headshot)"),
    ("in_jump", "В прыжке"),
    ("running", "На бегу"),
    ("crouching", "В приседе"),
    ("wallbang", "Через стену (wallbang)"),
    ("noscope", "Без прицела (noscope)"),
    ("through_smoke", "Через дым"),
    ("flashed", "Будучи ослеплённым"),
    ("long_range", "Дальняя дистанция"),
    ("knife", "Нож"),
    ("zeus", "Zeus / Taser"),
    ("first_blood", "Первая кровь"),
    ("multi_kill", "Мульти-убийство (2+)"),
    ("ace", "Эйс (5 убийств)"),
    ("clutch", "Клатч"),
    ("collateral", "Коллатерал"),
    ("post_plant", "После закладки бомбы"),
    ("defuse_kill", "Во время разминирования"),
    ("pistol_round", "Пистолетный раунд"),
    ("eco_kill", "Эко-раунд"),
    ("sniper_kill", "Из снайперской винтовки"),
    ("smg_kill", "Из пистолета-пулемёта"),
    ("rifle_kill", "Из винтовки"),
    ("shotgun_kill", "Из дробовика"),
    ("lmg_kill", "Из пулемёта"),
    ("grenade_kill", "Гранатой"),
    ("revenge", "Месть (revenge)"),
];

/// Conditions the game data can really report; others are hidden in settings.
pub fn is_flag_supported(game: GameKind, key: &str) -> bool {
    match key {
        "any_kill" | "headshot" | "knife" | "sniper_kill" | "smg_kill" | "rifle_kill"
        | "shotgun_kill" | "lmg_kill" | "grenade_kill" => true,
        "zeus" | "multi_kill" | "ace" | "through_smoke" | "flashed" => game != GameKind::Cs16,
        _ => false,
    }
}

/// Weapons available as additional trigger conditions.
pub const WEAPONS: &[(&str, &str)] = &[
    ("ak47", "AK-47"),
    ("m4a4", "M4A4"),
    ("m4a1", "M4A1-S"),
    ("awp", "AWP"),
    ("ssg08", "SSG 08"),
    ("deagle", "Desert Eagle"),
    ("usp", "USP-S"),
    ("glock", "Glock-18"),
    ("p250", "P250"),
    ("fiveseven", "Five-SeveN"),
    ("tec9", "Tec-9"),
    ("mac10", "MAC-10"),
    ("mp9", "MP9"),
    ("p90", "P90"),
    ("nova", "Nova"),
    ("xm1014", "XM1014"),
    ("m249", "M249"),
    ("negev", "Negev"),
    ("knife", "Нож"),
    ("taser", "Zeus"),
    ("hegrenade", "HE-граната"),
    ("molotov", "Молотов"),
    ("flashbang", "Флешка"),
    ("smokegrenade", "Дымовая"),
];

pub fn canonical_weapon(raw: &str) -> &str {
    let w = raw.trim();
    let w = w.strip_prefix("weapon_").unwrap_or(w);
    let w = w.strip_prefix("item_").unwrap_or(w);
    match w {
        "m4a1_silencer" | "m4a1" => "m4a1",
        "usp_silencer" | "usp" => "usp",
        "knife_default_ct" | "knife_default_t" | "knife_t" | "knife_ct" => "knife",
        "incgrenade" => "molotov",
        "glock18" => "glock",
        "scout" => "ssg08",
        "grenade" => "hegrenade",
        "" => "unknown",
        other => other,
    }
}

pub fn weapon_label(id: &str) -> String {
    let canon = canonical_weapon(id);
    WEAPONS
        .iter()
        .find(|(key, _)| *key == canon)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| canon.to_string())
}

pub fn describe_event(flags: &HashSet<String>, weapon: Option<&str>) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (key, label) in KILL_FLAGS {
        if *key == "any_kill" {
            continue;
        }
        if flags.contains(*key) {
            parts.push((*label).to_string());
        }
    }
    if let Some(w) = weapon {
        parts.push(weapon_label(w));
    }
    if parts.is_empty() {
        if flags.contains("any_kill") {
            "Убийство".to_string()
        } else {
            "Событие".to_string()
        }
    } else {
        parts.join(" · ")
    }
}

pub fn slug_for_event(flags: &HashSet<String>, weapon: Option<&str>) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (key, _) in KILL_FLAGS {
        if *key == "any_kill" {
            continue;
        }
        if flags.contains(*key) {
            parts.push((*key).to_string());
        }
    }
    if let Some(w) = weapon {
        parts.push(canonical_weapon(w).to_string());
    }
    if parts.is_empty() {
        parts.push("kill".to_string());
    }
    let raw = parts.join("-");
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "kill".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    pub game: GameKind,
    pub game_path: String,
    pub player_nickname: String,
    pub beta_seen: bool,
    pub screenshot_dir: String,
    pub webhooks_file: String,
    /// Webhook URLs pasted into the app. Stored locally in %APPDATA%.
    pub webhooks_text: String,
    pub minimize_on_start: bool,
    pub gsi_enabled: bool,
    pub log_watch_enabled: bool,
    pub filters: Filters,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game: GameKind::default(),
            game_path: String::new(),
            player_nickname: String::new(),
            beta_seen: false,
            screenshot_dir: String::new(),
            webhooks_file: "webhook.txt".to_string(),
            webhooks_text: String::new(),
            minimize_on_start: true,
            gsi_enabled: true,
            log_watch_enabled: true,
            filters: Filters::default(),
        }
    }
}

impl PartialEq for Filters {
    fn eq(&self, other: &Self) -> bool {
        self.any_kill == other.any_kill
            && self.headshot == other.headshot
            && self.in_jump == other.in_jump
            && self.running == other.running
            && self.crouching == other.crouching
            && self.wallbang == other.wallbang
            && self.noscope == other.noscope
            && self.through_smoke == other.through_smoke
            && self.flashed == other.flashed
            && self.long_range == other.long_range
            && self.knife == other.knife
            && self.zeus == other.zeus
            && self.first_blood == other.first_blood
            && self.multi_kill == other.multi_kill
            && self.ace == other.ace
            && self.clutch == other.clutch
            && self.collateral == other.collateral
            && self.post_plant == other.post_plant
            && self.defuse_kill == other.defuse_kill
            && self.pistol_round == other.pistol_round
            && self.eco_kill == other.eco_kill
            && self.sniper_kill == other.sniper_kill
            && self.smg_kill == other.smg_kill
            && self.rifle_kill == other.rifle_kill
            && self.shotgun_kill == other.shotgun_kill
            && self.lmg_kill == other.lmg_kill
            && self.grenade_kill == other.grenade_kill
            && self.revenge == other.revenge
            && self.weapons == other.weapons
            && self.cooldown_ms == other.cooldown_ms
            && (self.sensitivity - other.sensitivity).abs() < f32::EPSILON
            && self.delay_ms == other.delay_ms
            && (self.region_x - other.region_x).abs() < f32::EPSILON
            && (self.region_y - other.region_y).abs() < f32::EPSILON
            && (self.region_w - other.region_w).abs() < f32::EPSILON
            && (self.region_h - other.region_h).abs() < f32::EPSILON
            && self.discord_send == other.discord_send
            && self.screen_detect == other.screen_detect
    }
}

#[derive(Clone, Debug)]
pub struct KillEvent {
    pub flags: HashSet<String>,
    pub weapon: Option<String>,
    pub killer: Option<String>,
    pub victim: Option<String>,
    pub headshot: bool,
    pub source: String,
}

impl KillEvent {
    pub fn any_kill(source: &str) -> Self {
        let mut flags = HashSet::new();
        flags.insert("any_kill".to_string());
        Self {
            flags,
            weapon: None,
            killer: None,
            victim: None,
            headshot: false,
            source: source.to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Thumb {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct ScreenshotInfo {
    pub path: String,
    pub filename: String,
    pub game: GameKind,
    pub title: String,
    pub headshot: bool,
    pub weapon: Option<String>,
    pub killer: Option<String>,
    pub victim: Option<String>,
    pub map: Option<String>,
    pub source: String,
    pub time: String,
    pub discord: bool,
    pub thumb: Option<Thumb>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug)]
pub enum UiEvent {
    Status {
        text: String,
        running: Option<bool>,
    },
    Screenshot(ScreenshotInfo),
    Toast {
        text: String,
        kind: ToastKind,
    },
    UpdateStatus(String),
    SessionMeta {
        map: Option<String>,
        player: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cs16_cs_exe() {
        assert_eq!(
            GameKind::detect_from_exe("C:\\Games\\Counter-Strike 1.6\\cs.exe"),
            Some(GameKind::Cs16)
        );
        assert_eq!(
            GameKind::detect_from_exe("C:\\Games\\CS2\\cs2.exe"),
            Some(GameKind::Cs2)
        );
    }

    #[test]
    fn weapon_aliases_are_canonical() {
        assert_eq!(canonical_weapon("weapon_ak47"), "ak47");
        assert_eq!(canonical_weapon("m4a1_silencer"), "m4a1");
        assert_eq!(canonical_weapon("usp_silencer"), "usp");
    }

    #[test]
    fn filters_match_flags_and_weapons() {
        let mut f = Filters::default();
        f.any_kill = false;
        f.headshot = true;
        let mut flags = HashSet::new();
        flags.insert("headshot".to_string());
        assert!(f.matches(&flags, Some("ak47")));
        flags.clear();
        flags.insert("any_kill".to_string());
        assert!(!f.matches(&flags, None));
        f.weapons.push("ak47".to_string());
        assert!(f.matches(&flags, Some("weapon_ak47")));
    }

    #[test]
    fn slug_is_ascii() {
        let mut flags = HashSet::new();
        flags.insert("headshot".to_string());
        assert_eq!(slug_for_event(&flags, Some("ak47")), "headshot-ak47");
    }
}
