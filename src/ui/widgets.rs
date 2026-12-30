use super::theme::*;
use egui::{Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Stop,
    Check,
    Gear,
    Close,
    Minus,
    Folder,
    Camera,
    Refresh,
    Back,
    External,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    SmallPrimary,
    SmallSecondary,
    SmallGhost,
}

pub fn draw_icon(p: &egui::Painter, icon: Icon, c: Pos2, s: f32, color: Color32) {
    let w = (s * 0.14).max(1.6);
    let stroke = Stroke::new(w, color);
    match icon {
        Icon::Play => {
            let pts = vec![
                egui::pos2(c.x - s * 0.34, c.y - s * 0.5),
                egui::pos2(c.x + s * 0.52, c.y),
                egui::pos2(c.x - s * 0.34, c.y + s * 0.5),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Stop => {
            let r = Rect::from_center_size(c, egui::vec2(s * 0.78, s * 0.78));
            p.rect_filled(r, Rounding::same(s * 0.18), color);
        }
        Icon::Check => {
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.42, c.y + s * 0.02),
                    egui::pos2(c.x - s * 0.1, c.y + s * 0.34),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.1, c.y + s * 0.34),
                    egui::pos2(c.x + s * 0.44, c.y - s * 0.32),
                ],
                stroke,
            );
        }
        Icon::Gear => {
            p.circle_stroke(c, s * 0.3, stroke);
            p.circle_filled(c, s * 0.1, color);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                p.line_segment(
                    [
                        egui::pos2(c.x + a.cos() * s * 0.42, c.y + a.sin() * s * 0.42),
                        egui::pos2(c.x + a.cos() * s * 0.62, c.y + a.sin() * s * 0.62),
                    ],
                    stroke,
                );
            }
        }
        Icon::Close => {
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.36, c.y - s * 0.36),
                    egui::pos2(c.x + s * 0.36, c.y + s * 0.36),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x + s * 0.36, c.y - s * 0.36),
                    egui::pos2(c.x - s * 0.36, c.y + s * 0.36),
                ],
                stroke,
            );
        }
        Icon::Minus => {
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.38, c.y),
                    egui::pos2(c.x + s * 0.38, c.y),
                ],
                stroke,
            );
        }
        Icon::Folder => {
            let r = Rect::from_center_size(c, egui::vec2(s * 0.9, s * 0.66));
            p.rect_stroke(r, Rounding::same(s * 0.12), stroke);
            p.line_segment(
                [
                    egui::pos2(r.left(), r.top() + s * 0.06),
                    egui::pos2(r.left() + s * 0.34, r.top() + s * 0.06),
                ],
                stroke,
            );
        }
        Icon::Camera => {
            let body = Rect::from_center_size(c, egui::vec2(s * 0.95, s * 0.68));
            p.rect_stroke(body, Rounding::same(s * 0.16), stroke);
            p.circle_stroke(c, s * 0.2, stroke);
            p.rect_filled(
                Rect::from_center_size(
                    egui::pos2(c.x - s * 0.22, body.top()),
                    egui::vec2(s * 0.28, s * 0.12),
                ),
                Rounding::same(2.0),
                color,
            );
        }
        Icon::Refresh => {
            p.circle_stroke(c, s * 0.38, stroke);
            let a = -0.9_f32;
            let tip = egui::pos2(c.x + a.cos() * s * 0.38, c.y + a.sin() * s * 0.38);
            p.line_segment([tip, egui::pos2(tip.x - s * 0.12, tip.y - s * 0.2)], stroke);
            p.line_segment([tip, egui::pos2(tip.x + s * 0.2, tip.y + s * 0.04)], stroke);
        }
        Icon::Back => {
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.32, c.y),
                    egui::pos2(c.x + s * 0.38, c.y),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.32, c.y),
                    egui::pos2(c.x + s * 0.02, c.y - s * 0.32),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.32, c.y),
                    egui::pos2(c.x + s * 0.02, c.y + s * 0.32),
                ],
                stroke,
            );
        }
        Icon::External => {
            p.line_segment(
                [
                    egui::pos2(c.x - s * 0.3, c.y + s * 0.3),
                    egui::pos2(c.x + s * 0.3, c.y - s * 0.3),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x + s * 0.02, c.y - s * 0.3),
                    egui::pos2(c.x + s * 0.3, c.y - s * 0.3),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x + s * 0.3, c.y - s * 0.3),
                    egui::pos2(c.x + s * 0.3, c.y - s * 0.02),
                ],
                stroke,
            );
        }
    }
}

pub fn draw_button(
    ui: &mut Ui,
    rect: Rect,
    id_salt: &str,
    label: &str,
    kind: BtnKind,
    enabled: bool,
    icon: Option<Icon>,
) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, ui.id().with(("btn", id_salt)), sense);
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("h"), resp.hovered() && enabled, 0.14);
    let small = matches!(
        kind,
        BtnKind::SmallPrimary | BtnKind::SmallSecondary | BtnKind::SmallGhost
    );
    let font_size = if small { 12.5 } else { 15.0 };

    let (bg, fg, border) = if !enabled {
        (SURFACE_2, MUTED_2, BORDER)
    } else {
        match kind {
            BtnKind::Primary | BtnKind::SmallPrimary => (
                lc(PRIMARY, Color32::from_rgb(255, 222, 229), t),
                ON_PRIMARY,
                PRIMARY,
            ),
            BtnKind::Secondary | BtnKind::SmallSecondary => (
                lc(SURFACE_2, SURFACE_3, t),
                TEXT,
                lc(PRIMARY_CONTAINER, PRIMARY, t * 0.6),
            ),
            BtnKind::Ghost | BtnKind::SmallGhost => (
                Color32::from_rgba_unmultiplied(255, 255, 255, (t * 14.0) as u8),
                lc(MUTED, TEXT, t),
                Color32::from_rgba_unmultiplied(0, 0, 0, 0),
            ),
            BtnKind::Danger => (
                lc(
                    Color32::from_rgb(96, 30, 44),
                    Color32::from_rgb(124, 40, 56),
                    t,
                ),
                Color32::from_rgb(255, 214, 218),
                ERROR,
            ),
        }
    };

    let rounding = Rounding::same(rect.height() * 0.5);
    let p = ui.painter();
    if enabled && matches!(kind, BtnKind::Primary | BtnKind::SmallPrimary) {
        p.rect_filled(
            rect.expand(4.0 + 2.0 * t),
            rounding,
            Color32::from_rgba_unmultiplied(255, 179, 193, if resp.hovered() { 34 } else { 16 }),
        );
    }
    p.rect_filled(rect, rounding, bg);
    if border.a() > 0 {
        p.rect_stroke(rect, rounding, Stroke::new(1.0, border));
    }

    let text_w = label.chars().count() as f32 * font_size * 0.56;
    let icon_part = if icon.is_some() && !label.is_empty() {
        font_size + 6.0
    } else {
        0.0
    };
    let total = text_w + icon_part;
    let start_x = rect.center().x - total * 0.5;
    if let Some(ic) = icon {
        let cx = if label.is_empty() {
            rect.center().x
        } else {
            start_x + font_size * 0.5
        };
        draw_icon(p, ic, egui::pos2(cx, rect.center().y), font_size + 2.0, fg);
    }
    if !label.is_empty() {
        let tx = if icon.is_some() {
            start_x + icon_part
        } else {
            rect.center().x - text_w * 0.5
        };
        let clip = Rect::from_min_max(
            egui::pos2(tx, rect.top()),
            egui::pos2(rect.right() - 4.0, rect.bottom()),
        );
        let cp = p.with_clip_rect(clip);
        cp.text(
            egui::pos2(tx, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(font_size),
            fg,
        );
    }
    resp.clicked() && enabled
}

pub fn draw_icon_button(ui: &mut Ui, rect: Rect, id_salt: &str, icon: Icon, danger: bool) -> bool {
    let resp = ui.interact(rect, ui.id().with(("iconbtn", id_salt)), Sense::click());
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let transparent = Color32::from_rgba_unmultiplied(255, 255, 255, 0);
    let target = if danger {
        Color32::from_rgb(120, 35, 50)
    } else {
        SURFACE_2
    };
    let p = ui.painter();
    if t > 0.01 {
        p.rect_filled(rect, Rounding::same(12.0), lc(transparent, target, t));
    }
    draw_icon(p, icon, rect.center(), 14.0, lc(MUTED, TEXT, t));
    resp.clicked()
}

pub fn option_row(ui: &mut Ui, rect: Rect, id_salt: &str, label: &str, value: &mut bool) -> bool {
    let resp = ui.interact(rect, ui.id().with(("opt", id_salt)), Sense::click());
    let hov = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let sw = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("sw"), *value, 0.12);
    let p = ui.painter();
    p.rect_filled(
        rect,
        Rounding::same(14.0),
        lc(SURFACE, SURFACE_2, hov * 0.7),
    );
    p.rect_stroke(
        rect,
        Rounding::same(14.0),
        Stroke::new(1.0, lc(BORDER, SURFACE_3, hov)),
    );
    let label_clip = Rect::from_min_max(
        egui::pos2(rect.left() + 12.0, rect.top()),
        egui::pos2(rect.right() - 64.0, rect.bottom()),
    );
    p.with_clip_rect(label_clip).text(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        if *value { TEXT } else { MUTED },
    );
    let track = Rect::from_center_size(
        egui::pos2(rect.right() - 38.0, rect.center().y),
        egui::vec2(46.0, 26.0),
    );
    p.rect_filled(track, Rounding::same(13.0), lc(SURFACE_3, PRIMARY, sw));
    let knob_x = track.left() + 13.0 + sw * (track.width() - 26.0);
    p.circle_filled(
        egui::pos2(knob_x, track.center().y),
        9.0,
        lc(MUTED, ON_PRIMARY, sw),
    );
    if resp.clicked() {
        *value = !*value;
        true
    } else {
        false
    }
}

pub fn draw_chip(ui: &mut Ui, rect: Rect, id_salt: &str, label: &str, selected: &mut bool) -> bool {
    let resp = ui.interact(rect, ui.id().with(("chip", id_salt)), Sense::click());
    let hov = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let p = ui.painter();
    let fill = if *selected {
        PRIMARY_CONTAINER
    } else {
        lc(SURFACE, SURFACE_2, hov)
    };
    let border = if *selected {
        PRIMARY
    } else {
        lc(BORDER, SURFACE_3, hov)
    };
    p.rect_filled(rect, Rounding::same(15.0), fill);
    p.rect_stroke(rect, Rounding::same(15.0), Stroke::new(1.0, border));
    if *selected {
        let c = egui::pos2(rect.left() + 17.0, rect.center().y);
        p.circle_filled(c, 7.0, PRIMARY);
        draw_icon(p, Icon::Check, c, 8.0, ON_PRIMARY);
        let clip = Rect::from_min_max(
            egui::pos2(rect.left() + 30.0, rect.top()),
            egui::pos2(rect.right() - 4.0, rect.bottom()),
        );
        p.with_clip_rect(clip).text(
            egui::pos2(rect.left() + 30.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.0),
            ON_PRIMARY_CONTAINER,
        );
    } else {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.0),
            MUTED,
        );
    }
    if resp.clicked() {
        *selected = !*selected;
        true
    } else {
        false
    }
}

pub fn segment_button(ui: &mut Ui, rect: Rect, id_salt: &str, label: &str, selected: bool) -> bool {
    let resp = ui.interact(rect, ui.id().with(("seg", id_salt)), Sense::click());
    let hov = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let p = ui.painter();
    let fill = if selected {
        PRIMARY_CONTAINER
    } else {
        lc(SURFACE, SURFACE_2, hov)
    };
    let border = if selected {
        PRIMARY
    } else {
        lc(BORDER, SURFACE_3, hov)
    };
    p.rect_filled(rect, Rounding::same(16.0), fill);
    p.rect_stroke(rect, Rounding::same(16.0), Stroke::new(1.0, border));
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.5),
        if selected {
            ON_PRIMARY_CONTAINER
        } else {
            MUTED
        },
    );
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
pub fn slider_f32(
    ui: &mut Ui,
    rect: Rect,
    id_salt: &str,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    suffix: &str,
    decimals: usize,
) -> bool {
    let val_text = format!("{:.*}{}", decimals, *value, suffix);
    let track = Rect::from_min_size(
        egui::pos2(rect.left(), rect.bottom() - 14.0),
        egui::vec2(rect.width(), 6.0),
    );
    let resp = ui.interact(
        rect,
        ui.id().with(("slider", id_salt)),
        Sense::click_and_drag(),
    );
    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let f = ((pos.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
            let mut nv = min + (max - min) * f;
            nv = if decimals == 0 {
                nv.round()
            } else {
                (nv * 100.0).round() / 100.0
            };
            if (nv - *value).abs() > f32::EPSILON {
                *value = nv;
                changed = true;
            }
        }
    }
    let frac = ((*value - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    let p = ui.painter();
    p.text(
        egui::pos2(rect.left(), rect.top() + 10.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        MUTED,
    );
    p.text(
        egui::pos2(rect.right(), rect.top() + 10.0),
        Align2::RIGHT_CENTER,
        val_text,
        FontId::proportional(12.0),
        PRIMARY,
    );
    p.rect_filled(track, Rounding::same(3.0), SURFACE_3);
    let fill_w = track.width() * frac;
    if fill_w > 0.5 {
        p.rect_filled(
            Rect::from_min_size(track.left_top(), egui::vec2(fill_w, track.height())),
            Rounding::same(3.0),
            PRIMARY,
        );
    }
    let knob = egui::pos2(track.left() + fill_w, track.center().y);
    p.circle_filled(knob, 8.0, TEXT);
    p.circle_stroke(knob, 8.0, Stroke::new(2.0, PRIMARY));
    changed
}

pub fn card(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui, Rect)) -> Rect {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, height), Sense::hover());
    {
        let p = ui.painter();
        p.rect_filled(rect, Rounding::same(26.0), SURFACE);
        p.rect_stroke(rect, Rounding::same(26.0), Stroke::new(1.0, BORDER));
    }
    add(ui, rect);
    rect
}
