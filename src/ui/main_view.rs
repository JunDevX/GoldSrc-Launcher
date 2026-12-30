use super::theme::*;
use super::widgets::*;
use super::Action;
use crate::model::{Config, GameKind, ScreenshotInfo};
use egui::{Align2, Color32, Context, FontId, Rect, Rounding, Sense, Stroke, TextureHandle, Ui};
use std::path::Path;

pub struct GalleryItem {
    pub info: ScreenshotInfo,
    pub texture: Option<TextureHandle>,
}

pub struct MainView<'a> {
    pub cfg: &'a Config,
    pub running: bool,
    pub status_text: &'a str,
    pub session_map: Option<&'a str>,
    pub session_player: Option<&'a str>,
    pub update_status: &'a str,
    pub webhooks_count: usize,
    pub gallery: &'a [GalleryItem],
    pub total_screenshots: usize,
}

pub fn draw_main(ui: &mut Ui, ctx: &Context, data: &MainView, actions: &mut Vec<Action>) {
    let full = ui.max_rect();
    let time = ctx.input(|i| i.time) as f32;
    let margin = 28.0_f32;
    let top = 84.0_f32;
    let content_bottom = full.bottom() - 112.0;
    let available_w = full.width() - margin * 2.0;
    let right_w = (available_w * 0.32).clamp(300.0, 380.0);
    let gap = 18.0;
    let left_w = available_w - right_w - gap;
    let left_x = full.left() + margin;
    let right_x = left_x + left_w + gap;

    draw_hero(
        ui,
        data,
        Rect::from_min_size(egui::pos2(left_x, top), egui::vec2(left_w, 208.0)),
        actions,
    );
    let status_rect = Rect::from_min_size(
        egui::pos2(left_x, top + 208.0 + 16.0),
        egui::vec2(left_w, 176.0),
    );
    draw_status(ui, data, status_rect, time);
    let stats_y = status_rect.bottom() + 16.0;
    let stats_h = (content_bottom - stats_y).max(84.0);
    draw_stats(
        ui,
        data,
        Rect::from_min_size(egui::pos2(left_x, stats_y), egui::vec2(left_w, stats_h)),
    );
    draw_gallery(
        ui,
        data,
        Rect::from_min_size(
            egui::pos2(right_x, top),
            egui::vec2(right_w, content_bottom - top),
        ),
        actions,
    );

    let launch_rect = Rect::from_min_size(
        egui::pos2(full.right() - margin - 216.0, full.bottom() - 26.0 - 62.0),
        egui::vec2(216.0, 62.0),
    );
    let (label, kind, icon) = if data.running {
        ("Остановить", BtnKind::Danger, Icon::Stop)
    } else {
        ("Запустить", BtnKind::Primary, Icon::Play)
    };
    if draw_button(
        ui,
        launch_rect,
        "launch_button",
        label,
        kind,
        true,
        Some(icon),
    ) {
        if data.running {
            actions.push(Action::StopSession);
        } else {
            actions.push(Action::StartSession);
        }
    }

    if data.running {
        draw_loading_dock(ui, full, data.status_text, time);
    }
}

fn draw_hero(ui: &mut Ui, data: &MainView, hero: Rect, actions: &mut Vec<Action>) {
    {
        let p = ui.painter();
        p.rect_filled(hero, Rounding::same(28.0), SURFACE);
        p.rect_stroke(hero, Rounding::same(28.0), Stroke::new(1.0, BORDER));
        let cp = p.with_clip_rect(hero);
        cp.circle_filled(
            egui::pos2(hero.right() - 40.0, hero.top() + 10.0),
            150.0,
            Color32::from_rgba_unmultiplied(123, 41, 72, 60),
        );
        cp.circle_filled(
            egui::pos2(hero.right() - 130.0, hero.bottom() + 20.0),
            110.0,
            Color32::from_rgba_unmultiplied(232, 192, 122, 18),
        );
        cp.text(
            egui::pos2(hero.right() - 30.0, hero.bottom() - 8.0),
            Align2::RIGHT_BOTTOM,
            "GS",
            FontId::proportional(96.0),
            Color32::from_rgba_unmultiplied(255, 179, 193, 24),
        );
        let pill = Rect::from_min_size(
            egui::pos2(hero.left() + 26.0, hero.top() + 22.0),
            egui::vec2(92.0, 26.0),
        );
        p.rect_filled(pill, Rounding::same(13.0), PRIMARY_CONTAINER);
        p.text(
            pill.center(),
            Align2::CENTER_CENTER,
            version_pill_text(),
            FontId::proportional(11.0),
            ON_PRIMARY_CONTAINER,
        );
        p.text(
            egui::pos2(hero.left() + 26.0, hero.top() + 78.0),
            Align2::LEFT_CENTER,
            "GoldSrc Launcher",
            FontId::proportional(36.0),
            TEXT,
        );
    }
    let sub_rect = Rect::from_min_size(
        egui::pos2(hero.left() + 26.0, hero.top() + 104.0),
        egui::vec2(hero.width() - 52.0, 42.0),
    );
    ui.allocate_ui_at_rect(sub_rect, |ui| {
        ui.set_max_width(sub_rect.width());
        ui.label(
            egui::RichText::new(
                "Лаунчер и скринфид для Counter-Strike 1.6, CS:GO и CS2: следит за киллфидом, сохраняет моменты убийств и при желании отправляет их в Discord.",
            )
            .size(13.5)
            .color(MUTED),
        );
    });
    let upd_rect = Rect::from_min_size(
        egui::pos2(hero.left() + 26.0, hero.bottom() - 50.0),
        egui::vec2(hero.width() - 52.0, 30.0),
    );
    {
        let p = ui.painter();
        let text_rect = Rect::from_min_max(
            upd_rect.left_top(),
            egui::pos2(upd_rect.right() - 112.0, upd_rect.bottom()),
        );
        p.with_clip_rect(text_rect).text(
            egui::pos2(text_rect.left(), text_rect.center().y),
            Align2::LEFT_CENTER,
            format!("Обновление · {}", data.update_status),
            FontId::proportional(12.0),
            MUTED,
        );
    }
    let check_rect = Rect::from_min_size(
        egui::pos2(upd_rect.right() - 104.0, upd_rect.top() + 1.0),
        egui::vec2(104.0, 28.0),
    );
    if draw_button(
        ui,
        check_rect,
        "check_updates_hero",
        "Проверить",
        BtnKind::SmallSecondary,
        true,
        Some(Icon::Refresh),
    ) {
        actions.push(Action::CheckUpdates);
    }
}

fn draw_status(ui: &mut Ui, data: &MainView, rect: Rect, time: f32) {
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(26.0), SURFACE);
    p.rect_stroke(rect, Rounding::same(26.0), Stroke::new(1.0, BORDER));
    p.text(
        egui::pos2(rect.left() + 26.0, rect.top() + 24.0),
        Align2::LEFT_CENTER,
        "СОСТОЯНИЕ",
        FontId::proportional(10.5),
        MUTED_2,
    );
    let game_label = data.cfg.game.label();
    let pill = Rect::from_min_size(
        egui::pos2(rect.left() + 26.0, rect.top() + 42.0),
        egui::vec2(64.0 + game_label.chars().count() as f32 * 7.0, 28.0),
    );
    p.rect_filled(pill, Rounding::same(14.0), PRIMARY_CONTAINER);
    p.text(
        pill.center(),
        Align2::CENTER_CENTER,
        game_label,
        FontId::proportional(12.0),
        ON_PRIMARY_CONTAINER,
    );
    let path_ok =
        !data.cfg.game_path.trim().is_empty() && Path::new(data.cfg.game_path.trim()).is_file();
    let path_text = if path_ok {
        format!("Игра найдена: {}", short_path(&data.cfg.game_path))
    } else {
        "Путь к .exe не задан — откройте настройки".to_string()
    };
    let path_clip = Rect::from_min_max(
        egui::pos2(pill.right() + 12.0, pill.top()),
        egui::pos2(rect.right() - 20.0, pill.bottom()),
    );
    p.with_clip_rect(path_clip).text(
        egui::pos2(path_clip.left(), pill.center().y),
        Align2::LEFT_CENTER,
        path_text,
        FontId::proportional(12.0),
        if path_ok { MUTED } else { ERROR },
    );

    let status_y = rect.top() + 96.0;
    if data.running {
        let pulse = 0.55 + 0.45 * (time * 4.0).sin().abs();
        p.circle_filled(
            egui::pos2(rect.left() + 32.0, status_y),
            5.0,
            Color32::from_rgba_unmultiplied(126, 217, 166, (pulse * 255.0) as u8),
        );
    }
    let text_rect = Rect::from_min_max(
        egui::pos2(rect.left() + 46.0, status_y - 13.0),
        egui::pos2(rect.right() - 24.0, status_y + 13.0),
    );
    p.with_clip_rect(text_rect).text(
        egui::pos2(text_rect.left(), status_y),
        Align2::LEFT_CENTER,
        data.status_text,
        FontId::proportional(16.0),
        TEXT,
    );

    let mut meta_parts: Vec<String> = Vec::new();
    if let Some(m) = data.session_map {
        meta_parts.push(m.to_string());
    }
    if let Some(pl) = data.session_player {
        meta_parts.push(pl.to_string());
    }
    let meta = if meta_parts.is_empty() {
        if data.cfg.game == GameKind::Cs16 {
            "Детект: лог CS 1.6 + экранный анализ киллфида".to_string()
        } else {
            "Детект: GSI + экранный анализ киллфида".to_string()
        }
    } else {
        meta_parts.join(" · ")
    };
    let meta_clip = Rect::from_min_max(
        egui::pos2(rect.left() + 26.0, rect.top() + 120.0),
        egui::pos2(rect.right() - 20.0, rect.top() + 148.0),
    );
    p.with_clip_rect(meta_clip).text(
        egui::pos2(meta_clip.left(), rect.top() + 134.0),
        Align2::LEFT_CENTER,
        meta,
        FontId::proportional(12.0),
        MUTED,
    );

    if data.running {
        let track = Rect::from_min_size(
            egui::pos2(rect.left() + 26.0, rect.bottom() - 22.0),
            egui::vec2(rect.width() - 52.0, 5.0),
        );
        p.rect_filled(track, Rounding::same(2.5), SURFACE_3);
        let shimmer_w = track.width() * 0.3;
        let travel = track.width() + shimmer_w;
        let sx = track.left() - shimmer_w + ((time * 260.0) % travel);
        let fill = Rect::from_min_max(
            egui::pos2(sx.max(track.left()), track.top()),
            egui::pos2((sx + shimmer_w).min(track.right()), track.bottom()),
        );
        if fill.width() > 0.5 {
            p.rect_filled(fill, Rounding::same(2.5), PRIMARY);
        }
    } else {
        p.text(
            egui::pos2(rect.left() + 26.0, rect.bottom() - 24.0),
            Align2::LEFT_CENTER,
            "Нажмите «Запустить», чтобы подключиться к игре",
            FontId::proportional(12.0),
            MUTED_2,
        );
    }
}

fn draw_stats(ui: &mut Ui, data: &MainView, rect: Rect) {
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(26.0), SURFACE);
    p.rect_stroke(rect, Rounding::same(26.0), Stroke::new(1.0, BORDER));
    let col_w = rect.width() / 3.0;
    let values = [
        data.total_screenshots.to_string(),
        if data.cfg.filters.discord_send {
            "Вкл".to_string()
        } else {
            "Выкл".to_string()
        },
        data.webhooks_count.to_string(),
    ];
    let labels = ["СКРИНШОТОВ", "DISCORD SEND", "ВЕБХУКОВ"];
    let colors = [
        TEXT,
        if data.cfg.filters.discord_send {
            SUCCESS
        } else {
            MUTED
        },
        if data.webhooks_count == 0 {
            ERROR
        } else {
            TEXT
        },
    ];
    for i in 0..3usize {
        let cx = rect.left() + col_w * (i as f32 + 0.5);
        let cy = rect.center().y;
        p.text(
            egui::pos2(cx, cy - 12.0),
            Align2::CENTER_CENTER,
            &values[i],
            FontId::proportional(24.0),
            colors[i],
        );
        p.text(
            egui::pos2(cx, cy + 16.0),
            Align2::CENTER_CENTER,
            labels[i],
            FontId::proportional(10.0),
            MUTED_2,
        );
        if i > 0 {
            let x = rect.left() + col_w * i as f32;
            p.line_segment(
                [
                    egui::pos2(x, rect.top() + 18.0),
                    egui::pos2(x, rect.bottom() - 18.0),
                ],
                Stroke::new(1.0, BORDER),
            );
        }
    }
}

fn draw_gallery(ui: &mut Ui, data: &MainView, rect: Rect, actions: &mut Vec<Action>) {
    {
        let p = ui.painter();
        p.rect_filled(rect, Rounding::same(26.0), SURFACE);
        p.rect_stroke(rect, Rounding::same(26.0), Stroke::new(1.0, BORDER));
        p.text(
            egui::pos2(rect.left() + 22.0, rect.top() + 28.0),
            Align2::LEFT_CENTER,
            "Скриншоты",
            FontId::proportional(18.0),
            TEXT,
        );
        let pill = Rect::from_min_size(
            egui::pos2(rect.right() - 22.0 - 40.0, rect.top() + 16.0),
            egui::vec2(40.0, 24.0),
        );
        p.rect_filled(pill, Rounding::same(12.0), SURFACE_2);
        p.text(
            pill.center(),
            Align2::CENTER_CENTER,
            data.total_screenshots.to_string(),
            FontId::proportional(11.5),
            PRIMARY,
        );
    }

    let inner_x = rect.left() + 20.0;
    let inner_w = rect.width() - 40.0;
    let preview = Rect::from_min_size(
        egui::pos2(inner_x, rect.top() + 58.0),
        egui::vec2(
            inner_w,
            (inner_w * 9.0 / 16.0).max(120.0).min(rect.height() * 0.42),
        ),
    );
    match data.gallery.first() {
        Some(item) => match &item.texture {
            Some(tex) => {
                {
                    let p = ui.painter();
                    p.rect_filled(preview, Rounding::same(18.0), SURFACE_2);
                    p.image(
                        tex.id(),
                        preview.shrink(3.0),
                        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    p.rect_stroke(
                        preview,
                        Rounding::same(18.0),
                        Stroke::new(1.0, PRIMARY_CONTAINER),
                    );
                    let cap = Rect::from_min_size(
                        egui::pos2(preview.left() + 1.0, preview.bottom() - 40.0),
                        egui::vec2(preview.width() - 2.0, 39.0),
                    );
                    p.rect_filled(
                        cap,
                        Rounding::ZERO,
                        Color32::from_rgba_unmultiplied(10, 5, 7, 190),
                    );
                    let cp = p.with_clip_rect(preview.shrink(1.0));
                    cp.text(
                        egui::pos2(preview.left() + 14.0, preview.bottom() - 20.0),
                        Align2::LEFT_CENTER,
                        &item.info.title,
                        FontId::proportional(13.0),
                        TEXT,
                    );
                }
                if draw_button(
                    ui,
                    preview,
                    "open_latest_shot",
                    "",
                    BtnKind::Ghost,
                    true,
                    None,
                ) {
                    actions.push(Action::OpenScreenshot(item.info.path.clone()));
                }
            }
            None => draw_empty_preview(ui, preview, "Превью недоступно"),
        },
        None => draw_empty_preview(ui, preview, "Здесь появятся ваши лучшие моменты"),
    }

    let mut y = preview.bottom() + 14.0;
    let list_bottom = rect.bottom() - 58.0;
    let max_rows = (((list_bottom - y) / 46.0).floor().max(0.0)) as usize;
    for (idx, item) in data
        .gallery
        .iter()
        .enumerate()
        .skip(1)
        .take(max_rows.min(4))
    {
        let row = Rect::from_min_size(egui::pos2(inner_x, y), egui::vec2(inner_w, 42.0));
        let resp = ui.interact(row, ui.id().with(("gallery_row", idx)), Sense::click());
        let t = ui
            .ctx()
            .animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        {
            let p = ui.painter();
            if t > 0.01 {
                p.rect_filled(row, Rounding::same(12.0), lc(SURFACE, SURFACE_2, t));
            }
            let thumb_rect = Rect::from_min_size(
                egui::pos2(row.left() + 4.0, row.top() + 6.0),
                egui::vec2(54.0, 30.0),
            );
            if let Some(tex) = &item.texture {
                p.image(
                    tex.id(),
                    thumb_rect,
                    Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                p.rect_stroke(thumb_rect, Rounding::same(6.0), Stroke::new(1.0, BORDER));
            } else {
                p.rect_filled(thumb_rect, Rounding::same(6.0), SURFACE_2);
            }
            let text_clip = Rect::from_min_max(
                egui::pos2(thumb_rect.right() + 10.0, row.top()),
                egui::pos2(row.right() - 6.0, row.bottom()),
            );
            let cp = p.with_clip_rect(text_clip);
            cp.text(
                egui::pos2(text_clip.left(), row.top() + 14.0),
                Align2::LEFT_CENTER,
                &item.info.title,
                FontId::proportional(12.0),
                TEXT,
            );
            cp.text(
                egui::pos2(text_clip.left(), row.top() + 30.0),
                Align2::LEFT_CENTER,
                format!("{} · {}", item.info.game.label(), item.info.time),
                FontId::proportional(10.5),
                MUTED,
            );
        }
        if resp.clicked() {
            actions.push(Action::OpenScreenshot(item.info.path.clone()));
        }
        y += 46.0;
    }

    let folder_rect = Rect::from_min_size(
        egui::pos2(inner_x, rect.bottom() - 48.0),
        egui::vec2(inner_w, 34.0),
    );
    if draw_button(
        ui,
        folder_rect,
        "open_shots_folder",
        "Открыть папку скриншотов",
        BtnKind::SmallSecondary,
        true,
        Some(Icon::Folder),
    ) {
        actions.push(Action::OpenFolder);
    }
}

fn draw_empty_preview(ui: &mut Ui, rect: Rect, text: &str) {
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(18.0), SURFACE_2);
    p.rect_stroke(rect, Rounding::same(18.0), Stroke::new(1.0, BORDER));
    draw_icon(
        p,
        Icon::Camera,
        egui::pos2(rect.center().x, rect.center().y - 16.0),
        26.0,
        MUTED_2,
    );
    let text_rect = Rect::from_min_max(
        egui::pos2(rect.left() + 16.0, rect.center().y + 4.0),
        egui::pos2(rect.right() - 16.0, rect.bottom() - 10.0),
    );
    p.with_clip_rect(text_rect).text(
        text_rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        MUTED_2,
    );
}

fn draw_loading_dock(ui: &mut Ui, full: Rect, status_text: &str, time: f32) {
    let bob = (time * 2.4).sin() * 3.0;
    let dock_w = 430.0_f32.min(full.width() - 520.0).max(320.0);
    let dock = Rect::from_center_size(
        egui::pos2(full.center().x, full.bottom() - 26.0 - 29.0 + bob),
        egui::vec2(dock_w, 58.0),
    );
    let p = ui.painter();
    p.rect_filled(
        dock.expand(5.0),
        Rounding::same(34.0),
        Color32::from_rgba_unmultiplied(255, 179, 193, 16),
    );
    p.rect_filled(dock, Rounding::same(29.0), SURFACE_2);
    p.rect_stroke(
        dock,
        Rounding::same(29.0),
        Stroke::new(1.0, PRIMARY_CONTAINER),
    );
    let c = egui::pos2(dock.left() + 30.0, dock.center().y - 4.0);
    p.circle_stroke(c, 10.0, Stroke::new(2.2, SURFACE_3));
    let ang = time * 4.5;
    p.circle_filled(
        egui::pos2(c.x + ang.cos() * 10.0, c.y + ang.sin() * 10.0),
        3.2,
        PRIMARY,
    );
    let text_rect = Rect::from_min_max(
        egui::pos2(dock.left() + 52.0, dock.top() + 6.0),
        egui::pos2(dock.right() - 18.0, dock.bottom() - 12.0),
    );
    p.with_clip_rect(text_rect).text(
        egui::pos2(text_rect.left(), text_rect.center().y),
        Align2::LEFT_CENTER,
        status_text,
        FontId::proportional(13.0),
        TEXT,
    );
    let track = Rect::from_min_size(
        egui::pos2(dock.left() + 18.0, dock.bottom() - 12.0),
        egui::vec2(dock.width() - 36.0, 4.0),
    );
    p.rect_filled(track, Rounding::same(2.0), SURFACE_3);
    let shimmer_w = track.width() * 0.35;
    let travel = track.width() + shimmer_w;
    let sx = track.left() - shimmer_w + ((time * 220.0) % travel);
    let clip_rect = Rect::from_min_max(
        egui::pos2(sx.max(track.left()), track.top()),
        egui::pos2((sx + shimmer_w).min(track.right()), track.bottom()),
    );
    if clip_rect.width() > 0.5 {
        p.rect_filled(clip_rect, Rounding::same(2.0), PRIMARY);
    }
}
