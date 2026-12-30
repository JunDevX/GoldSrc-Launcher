use crate::model::{GameKind, Thumb, APP_VERSION};
use egui::{Color32, Context, FontId, Rounding, Stroke, TextureHandle};

pub const BG: Color32 = Color32::from_rgb(18, 8, 12);
pub const SURFACE: Color32 = Color32::from_rgb(33, 17, 24);
pub const SURFACE_2: Color32 = Color32::from_rgb(47, 25, 35);
pub const SURFACE_3: Color32 = Color32::from_rgb(64, 34, 46);
pub const PRIMARY: Color32 = Color32::from_rgb(255, 179, 193);
pub const ON_PRIMARY: Color32 = Color32::from_rgb(94, 17, 48);
pub const PRIMARY_CONTAINER: Color32 = Color32::from_rgb(123, 41, 72);
pub const ON_PRIMARY_CONTAINER: Color32 = Color32::from_rgb(255, 218, 224);
pub const ACCENT: Color32 = Color32::from_rgb(232, 192, 122);
pub const TEXT: Color32 = Color32::from_rgb(247, 232, 235);
pub const MUTED: Color32 = Color32::from_rgb(190, 156, 165);
pub const MUTED_2: Color32 = Color32::from_rgb(140, 105, 115);
pub const BORDER: Color32 = Color32::from_rgb(58, 31, 42);
pub const SUCCESS: Color32 = Color32::from_rgb(126, 217, 166);
pub const ERROR: Color32 = Color32::from_rgb(255, 138, 138);

pub fn lc(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn apply_style(ctx: &Context) {
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.extreme_bg_color = SURFACE_2;
    v.faint_bg_color = SURFACE;
    v.selection.bg_fill = PRIMARY_CONTAINER;
    v.selection.stroke = Stroke::new(1.0, PRIMARY);
    v.widgets.inactive.bg_fill = SURFACE_2;
    v.widgets.inactive.weak_bg_fill = SURFACE_2;
    v.widgets.hovered.bg_fill = SURFACE_3;
    v.widgets.active.bg_fill = SURFACE_3;
    v.window_rounding = Rounding::same(24.0);
    ctx.set_visuals(v);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    ctx.set_style(style);
}

pub fn make_texture(ctx: &Context, name: &str, thumb: &Thumb) -> TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [thumb.width as usize, thumb.height as usize],
        &thumb.rgba,
    );
    ctx.load_texture(name.to_string(), image, egui::TextureOptions::LINEAR)
}

pub fn short_path(path: &str) -> String {
    let p = std::path::Path::new(path);
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or(path);
    match p
        .parent()
        .and_then(|x| x.file_name())
        .and_then(|s| s.to_str())
    {
        Some(dir) => format!("…\\{}\\{}", dir, name),
        None => name.to_string(),
    }
}

pub fn parse_screenshot_filename(filename: &str) -> Option<(GameKind, String)> {
    let stem = filename.strip_suffix(".png").unwrap_or(filename);
    let parts: Vec<&str> = stem.split('_').collect();
    if parts.len() < 5 || parts[0] != "GoldSrc" {
        return None;
    }
    let game = GameKind::from_file_tag(parts[1]).unwrap_or(GameKind::Cs2);
    let slug = parts[4..].join("-");
    Some((game, slug))
}

pub fn title_from_slug(slug: &str) -> (String, bool, Option<String>) {
    use crate::model::{weapon_label, KILL_FLAGS, WEAPONS};
    let mut parts: Vec<String> = Vec::new();
    let mut headshot = false;
    let mut weapon: Option<String> = None;
    for token in slug.split('-').filter(|t| !t.is_empty()) {
        if token == "headshot" {
            headshot = true;
        }
        if let Some((_, label)) = KILL_FLAGS.iter().find(|(k, _)| *k == token) {
            if token != "any_kill" {
                parts.push((*label).to_string());
            }
        } else if WEAPONS.iter().any(|(k, _)| *k == token) {
            weapon = Some(token.to_string());
            parts.push(weapon_label(token));
        }
    }
    if parts.is_empty() {
        parts.push("Убийство".to_string());
    }
    (parts.join(" · "), headshot, weapon)
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn version_pill_text() -> String {
    format!("v{} · BETA", APP_VERSION)
}
