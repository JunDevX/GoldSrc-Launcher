use crate::model::{canonical_weapon, Filters, KillEvent};
use image::RgbaImage;
use serde_json::Value;
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// Parses a Counter-Strike 1.6 server log line, for example:
/// `L 12/29/2026 - 23:59:59: "Player<1><STEAM><CT>" killed "Bot<2><BOT><TERRORIST>" with "ak47" (headshot)`
pub fn parse_cs16_kill_line(line: &str) -> Option<KillEvent> {
    if !line.contains(" killed ") {
        return None;
    }
    let body = match line.find(": \"") {
        Some(idx) => &line[idx + 2..],
        None => line.trim(),
    };
    let parts: Vec<&str> = body.split('"').collect();
    if parts.len() < 6 {
        return None;
    }
    let killer_raw = parts[1].trim();
    let victim_raw = parts[3].trim();
    let weapon_raw = parts[5].trim();
    if killer_raw.is_empty() || victim_raw.is_empty() {
        return None;
    }
    let clean_name =
        |raw: &str| -> String { raw.split('<').next().unwrap_or(raw).trim().to_string() };
    let headshot = line.contains("(headshot)");
    let weapon = canonical_weapon(weapon_raw).to_string();

    let mut flags: HashSet<String> = HashSet::new();
    flags.insert("any_kill".to_string());
    if headshot {
        flags.insert("headshot".to_string());
    }
    match weapon.as_str() {
        "knife" => {
            flags.insert("knife".to_string());
        }
        "taser" => {
            flags.insert("zeus".to_string());
        }
        "awp" | "ssg08" | "scout" => {
            flags.insert("sniper_kill".to_string());
        }
        "hegrenade" | "molotov" | "flashbang" | "smokegrenade" => {
            flags.insert("grenade_kill".to_string());
        }
        _ => {}
    }

    Some(KillEvent {
        flags,
        weapon: Some(weapon),
        killer: Some(clean_name(killer_raw)),
        victim: Some(clean_name(victim_raw)),
        headshot,
        source: "CS 1.6 log".to_string(),
    })
}

/// Tracks Game State Integration payloads for CS:GO and CS2 and turns changes
/// of `round_kills` / `round_killhs` into kill events.
#[derive(Default)]
pub struct GsiTracker {
    prev_kills: Option<u64>,
    prev_hs: Option<u64>,
    pub map: Option<String>,
    pub player: Option<String>,
}

impl GsiTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle(&mut self, payload: &Value) -> Option<KillEvent> {
        if let Some(map) = payload.pointer("/map/name").and_then(|v| v.as_str()) {
            if !map.is_empty() {
                self.map = Some(map.to_string());
            }
        }
        if let Some(player) = payload.pointer("/player/name").and_then(|v| v.as_str()) {
            if !player.is_empty() {
                self.player = Some(player.to_string());
            }
        }

        let state = payload.pointer("/player/state")?;
        let kills = state.get("round_kills").and_then(|v| v.as_u64());
        let hs = state
            .get("round_killhs")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        let kills = kills?;
        let prev_kills = self.prev_kills.replace(kills);
        let prev_hs = self.prev_hs.replace(hs);

        let (pk, ph) = match (prev_kills, prev_hs) {
            (Some(a), Some(b)) => (a, b),
            _ => return None,
        };
        if kills <= pk {
            return None;
        }

        let new_kills = kills - pk;
        let hs_delta = hs.saturating_sub(ph);

        let mut flags: HashSet<String> = HashSet::new();
        flags.insert("any_kill".to_string());
        if hs_delta > 0 {
            flags.insert("headshot".to_string());
        }
        if new_kills >= 2 {
            flags.insert("multi_kill".to_string());
        }
        if new_kills >= 5 {
            flags.insert("ace".to_string());
        }
        if state.get("flashed").and_then(|v| v.as_f64()).unwrap_or(0.0) > 0.0 {
            flags.insert("flashed".to_string());
        }
        if state.get("smoked").and_then(|v| v.as_f64()).unwrap_or(0.0) > 0.0 {
            flags.insert("through_smoke".to_string());
        }

        let weapon = active_weapon(payload).map(|w| canonical_weapon(&w).to_string());
        if let Some(w) = &weapon {
            match w.as_str() {
                "knife" => {
                    flags.insert("knife".to_string());
                }
                "taser" => {
                    flags.insert("zeus".to_string());
                }
                "awp" | "ssg08" | "scout" => {
                    flags.insert("sniper_kill".to_string());
                }
                "hegrenade" | "molotov" | "incgrenade" | "flashbang" | "smokegrenade" => {
                    flags.insert("grenade_kill".to_string());
                }
                "ak47" | "m4a4" | "m4a1" | "galilar" | "famas" | "sg556" | "aug" => {
                    flags.insert("rifle_kill".to_string());
                }
                "mac10" | "mp9" | "mp7" | "mp5sd" | "ump45" | "p90" | "bizon" => {
                    flags.insert("smg_kill".to_string());
                }
                "nova" | "xm1014" | "mag7" | "sawedoff" => {
                    flags.insert("shotgun_kill".to_string());
                }
                "m249" | "negev" => {
                    flags.insert("lmg_kill".to_string());
                }
                _ => {}
            }
        }

        Some(KillEvent {
            flags,
            weapon,
            killer: self.player.clone(),
            victim: None,
            headshot: hs_delta > 0,
            source: "Game State Integration".to_string(),
        })
    }
}

fn active_weapon(payload: &Value) -> Option<String> {
    if let Some(name) = payload
        .pointer("/player/state/active_weapon/name")
        .and_then(|v| v.as_str())
    {
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    let weapons = payload.pointer("/player/weapons")?.as_object()?;
    let mut fallback: Option<String> = None;
    for (_, w) in weapons {
        let name = match w.get("name").and_then(|v| v.as_str()) {
            Some(n) if !n.is_empty() => n,
            _ => continue,
        };
        let state = w.get("state").and_then(|v| v.as_str()).unwrap_or("");
        if state == "active" {
            return Some(name.to_string());
        }
        if fallback.is_none() {
            fallback = Some(name.to_string());
        }
    }
    fallback
}

/// Watches the killfeed region of the game screen. A new kill row adds bright
/// pixels, so we only count positive brightness changes and require a cooldown.
pub struct ScreenWatcher {
    prev: Option<Vec<f32>>,
    last_trigger: Option<Instant>,
}

impl ScreenWatcher {
    pub fn new() -> Self {
        Self {
            prev: None,
            last_trigger: None,
        }
    }

    pub fn reset(&mut self) {
        self.prev = None;
    }

    pub fn observe(&mut self, image: &RgbaImage, filters: &Filters, now: Instant) -> bool {
        let cur = downsample(image, 48, 20);
        let prev = match self.prev.replace(cur.clone()) {
            Some(p) => p,
            None => return false,
        };
        let mut changed = 0u32;
        for (c, p) in cur.iter().zip(prev.iter()) {
            if c - p > 18.0 {
                changed += 1;
            }
        }
        let ratio = changed as f32 / cur.len().max(1) as f32;
        let sens = filters.sensitivity.clamp(0.1, 1.0);
        let threshold = 0.035 + (1.0 - sens) * 0.075;
        if ratio < threshold {
            return false;
        }
        let cooldown = Duration::from_millis(filters.cooldown_ms.max(400) as u64);
        let ready = self
            .last_trigger
            .map(|t| now.duration_since(t) >= cooldown)
            .unwrap_or(true);
        if ready {
            self.last_trigger = Some(now);
            true
        } else {
            false
        }
    }
}

impl Default for ScreenWatcher {
    fn default() -> Self {
        Self::new()
    }
}

fn downsample(img: &RgbaImage, gw: u32, gh: u32) -> Vec<f32> {
    let (w, h) = img.dimensions();
    let cells = (gw * gh) as usize;
    if w == 0 || h == 0 {
        return vec![0.0; cells];
    }
    let mut out = Vec::with_capacity(cells);
    for gy in 0..gh {
        let y0 = gy * h / gh;
        let y1 = ((gy + 1) * h / gh).max(y0 + 1).min(h);
        for gx in 0..gw {
            let x0 = gx * w / gw;
            let x1 = ((gx + 1) * w / gw).max(x0 + 1).min(w);
            let mut sum = 0.0f32;
            let mut count = 0u32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = img.get_pixel(x, y);
                    let luma = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
                    sum += luma;
                    count += 1;
                }
            }
            out.push(if count > 0 { sum / count as f32 } else { 0.0 });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cs16_headshot_line() {
        let line = r#"L 12/29/2026 - 23:59:59: "Player<1><STEAM_0:0:1><CT>" killed "Bot<2><BOT><TERRORIST>" with "ak47" (headshot)"#;
        let ev = parse_cs16_kill_line(line).expect("event");
        assert!(ev.headshot);
        assert_eq!(ev.weapon.as_deref(), Some("ak47"));
        assert_eq!(ev.killer.as_deref(), Some("Player"));
        assert_eq!(ev.victim.as_deref(), Some("Bot"));
        assert!(ev.flags.contains("headshot"));
        assert!(ev.flags.contains("any_kill"));
    }

    #[test]
    fn ignores_non_kill_lines() {
        assert!(parse_cs16_kill_line(
            r#"L 12/29/2026 - 23:59:59: "Player<1><STEAM><CT>" say "hi""#
        )
        .is_none());
    }

    #[test]
    fn gsi_detects_headshot_kill() {
        let mut tracker = GsiTracker::new();
        let first = serde_json::json!({
            "map": {"name": "de_mirage"},
            "player": {"name": "Tester", "state": {"round_kills": 0, "round_killhs": 0, "flashed": 0, "smoked": 0},
                       "weapons": {"weapon_0": {"name": "weapon_ak47", "state": "active"}}}
        });
        assert!(tracker.handle(&first).is_none());
        let second = serde_json::json!({
            "map": {"name": "de_mirage"},
            "player": {"name": "Tester", "state": {"round_kills": 1, "round_killhs": 1, "flashed": 120, "smoked": 0},
                       "weapons": {"weapon_0": {"name": "weapon_ak47", "state": "active"}}}
        });
        let ev = tracker.handle(&second).expect("kill");
        assert!(ev.headshot);
        assert_eq!(ev.weapon.as_deref(), Some("ak47"));
        assert!(ev.flags.contains("headshot"));
        assert!(ev.flags.contains("flashed"));
        assert!(ev.flags.contains("rifle_kill"));
        assert_eq!(tracker.map.as_deref(), Some("de_mirage"));
    }
}
