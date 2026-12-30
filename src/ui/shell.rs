use super::theme::*;
use super::widgets::*;
use super::Action;
use crate::model::ToastKind;
use egui::{Align2, Color32, Context, FontId, Rect, Rounding, Sense, Stroke, Ui};
use std::time::Instant;

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub created: Instant,
}

pub fn draw_topbar(ui: &mut Ui, ctx: &Context, settings_open: bool, actions: &mut Vec<Action>) {
    let full = ui.max_rect();
    let bar_h = 72.0;
    {
        let p = ui.painter();
        p.rect_filled(
            Rect::from_min_size(full.left_top(), egui::vec2(full.width(), bar_h)),
            Rounding::ZERO,
            Color32::from_rgb(15, 7, 11),
        );
        p.line_segment(
            [
                egui::pos2(full.left(), bar_h),
                egui::pos2(full.right(), bar_h),
            ],
            Stroke::new(1.0, Color32::from_rgb(45, 22, 30)),
        );
        let logo =
            Rect::from_min_size(egui::pos2(full.left() + 28.0, 16.0), egui::vec2(40.0, 40.0));
        p.rect_filled(logo, Rounding::same(14.0), PRIMARY_CONTAINER);
        p.text(
            logo.center(),
            Align2::CENTER_CENTER,
            "GS",
            FontId::proportional(15.0),
            ON_PRIMARY_CONTAINER,
        );
        p.text(
            egui::pos2(full.left() + 80.0, 36.0),
            Align2::LEFT_CENTER,
            "GoldSrc Launcher",
            FontId::proportional(18.0),
            TEXT,
        );
        let beta = Rect::from_min_size(
            egui::pos2(full.left() + 262.0, 25.0),
            egui::vec2(52.0, 22.0),
        );
        p.rect_filled(beta, Rounding::same(11.0), SURFACE_2);
        p.rect_stroke(
            beta,
            Rounding::same(11.0),
            Stroke::new(1.0, PRIMARY_CONTAINER),
        );
        p.text(
            beta.center(),
            Align2::CENTER_CENTER,
            "BETA",
            FontId::proportional(10.5),
            PRIMARY,
        );
    }

    let close_rect = Rect::from_min_size(
        egui::pos2(full.right() - 44.0, 16.0),
        egui::vec2(32.0, 40.0),
    );
    let min_rect = Rect::from_min_size(
        egui::pos2(close_rect.left() - 36.0, 16.0),
        egui::vec2(32.0, 40.0),
    );
    let settings_rect = Rect::from_min_size(
        egui::pos2(min_rect.left() - 12.0 - 148.0, 16.0),
        egui::vec2(148.0, 40.0),
    );

    if draw_icon_button(ui, close_rect, "win_close", Icon::Close, true) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    if draw_icon_button(ui, min_rect, "win_min", Icon::Minus, false) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }

    let (label, icon, kind) = if settings_open {
        ("Готово", Icon::Check, BtnKind::Primary)
    } else {
        ("Настройки", Icon::Gear, BtnKind::Secondary)
    };
    if draw_button(
        ui,
        settings_rect,
        "open_settings",
        label,
        kind,
        true,
        Some(icon),
    ) {
        actions.push(Action::ToggleSettings);
    }

    let drag_rect = Rect::from_min_max(
        egui::pos2(0.0, 0.0),
        egui::pos2(settings_rect.left() - 8.0, bar_h),
    );
    let drag = ui.interact(
        drag_rect,
        ui.id().with("title_drag"),
        Sense::click_and_drag(),
    );
    if drag.drag_started() {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

pub fn draw_toasts(ui: &mut Ui, toasts: &mut Vec<Toast>, ctx: &Context) {
    let now = Instant::now();
    toasts.retain(|t| now.duration_since(t.created) < std::time::Duration::from_secs(4));
    let full = ui.max_rect();
    let mut y = 84.0;
    for toast in toasts.iter().rev().take(4) {
        let elapsed = now.duration_since(toast.created).as_secs_f32();
        let alpha_f = if elapsed > 3.2 {
            ((4.0 - elapsed) / 0.8).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let width = ((toast.text.chars().count() as f32 * 7.2) + 64.0).clamp(240.0, 560.0);
        let rect = Rect::from_center_size(
            egui::pos2(full.center().x, y + 20.0),
            egui::vec2(width, 40.0),
        );
        let accent = match toast.kind {
            ToastKind::Info => PRIMARY,
            ToastKind::Success => SUCCESS,
            ToastKind::Error => ERROR,
        };
        let p = ui.painter();
        p.rect_filled(
            rect,
            Rounding::same(20.0),
            Color32::from_rgba_unmultiplied(47, 25, 35, (245.0 * alpha_f) as u8),
        );
        p.rect_stroke(
            rect,
            Rounding::same(20.0),
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(
                    accent.r(),
                    accent.g(),
                    accent.b(),
                    (170.0 * alpha_f) as u8,
                ),
            ),
        );
        p.circle_filled(
            egui::pos2(rect.left() + 20.0, rect.center().y),
            4.5,
            Color32::from_rgba_unmultiplied(
                accent.r(),
                accent.g(),
                accent.b(),
                (255.0 * alpha_f) as u8,
            ),
        );
        let clip = Rect::from_min_max(
            egui::pos2(rect.left() + 34.0, rect.top()),
            egui::pos2(rect.right() - 14.0, rect.bottom()),
        );
        p.with_clip_rect(clip).text(
            egui::pos2(clip.left(), rect.center().y),
            Align2::LEFT_CENTER,
            &toast.text,
            FontId::proportional(13.0),
            alpha(TEXT, (255.0 * alpha_f) as u8),
        );
        y += 46.0;
    }
    if !toasts.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(60));
    }
}

pub fn draw_beta_modal(ctx: &Context, actions: &mut Vec<Action>) {
    egui::Area::new(egui::Id::new("beta_modal"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            let screen = ui.ctx().screen_rect();
            let (scrim, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            let card = Rect::from_center_size(screen.center(), egui::vec2(540.0, 330.0));
            {
                let p = ui.painter();
                p.rect_filled(
                    scrim,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(5, 2, 4, 195),
                );
                p.rect_filled(
                    card.expand(26.0),
                    Rounding::same(46.0),
                    Color32::from_rgba_unmultiplied(255, 179, 193, 14),
                );
                p.rect_filled(card.expand(10.0), Rounding::same(36.0), Color32::from_rgba_unmultiplied(123, 41, 72, 26));
                p.rect_filled(card, Rounding::same(30.0), SURFACE);
                p.rect_stroke(card, Rounding::same(30.0), Stroke::new(1.0, PRIMARY_CONTAINER));
                let cp = p.with_clip_rect(card);
                cp.circle_filled(
                    egui::pos2(card.right() - 30.0, card.top() + 20.0),
                    150.0,
                    Color32::from_rgba_unmultiplied(123, 41, 72, 80),
                );
                cp.circle_filled(
                    egui::pos2(card.left() + 30.0, card.bottom() - 10.0),
                    110.0,
                    Color32::from_rgba_unmultiplied(232, 192, 122, 18),
                );
                let badge = Rect::from_min_size(
                    egui::pos2(card.left() + 34.0, card.top() + 34.0),
                    egui::vec2(104.0, 28.0),
                );
                p.rect_filled(badge, Rounding::same(14.0), PRIMARY_CONTAINER);
                p.text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    "BETA BUILD",
                    FontId::proportional(11.0),
                    ON_PRIMARY_CONTAINER,
                );
                p.text(
                    egui::pos2(card.left() + 34.0, card.top() + 100.0),
                    Align2::LEFT_CENTER,
                    "Вы в бета версии!",
                    FontId::proportional(31.0),
                    TEXT,
                );
            }
            let body_rect = Rect::from_min_size(
                egui::pos2(card.left() + 34.0, card.top() + 134.0),
                egui::vec2(card.width() - 68.0, 90.0),
            );
            ui.allocate_ui_at_rect(body_rect, |ui| {
                ui.set_max_width(body_rect.width());
                ui.label(
                    egui::RichText::new(
                        "Добро пожаловать в BETA BUILD программы, если вы сюда попали случайно то закройте программу и дождитесь полноценного релиза.",
                    )
                    .size(15.0)
                    .color(MUTED),
                );
            });
            let btn = Rect::from_min_size(
                egui::pos2(card.right() - 34.0 - 176.0, card.bottom() - 34.0 - 50.0),
                egui::vec2(176.0, 50.0),
            );
            if draw_button(ui, btn, "beta_start", "Начать", BtnKind::Primary, true, Some(Icon::Play)) {
                actions.push(Action::DismissBeta);
            }
        });
}
