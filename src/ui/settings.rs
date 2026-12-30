use super::theme::*;
use super::widgets::*;
use super::Action;
use crate::config::{self, AppPaths};
use crate::model::{is_flag_supported, Config, GameKind, KILL_FLAGS, WEAPONS};
use egui::{Align2, Color32, Context, FontId, Rect, Rounding, Stroke, Ui};

pub fn draw_settings_ui(
    ui: &mut Ui,
    _ctx: &Context,
    cfg: &mut Config,
    webhooks: &[String],
    update_status: &str,
    paths: &AppPaths,
    actions: &mut Vec<Action>,
) -> bool {
    let before = cfg.clone();
    let shot_dir = paths.screenshot_dir(cfg).display().to_string();
    let webhook_file = config::webhook_file_display(cfg);

    let full = ui.max_rect();
    let area = Rect::from_min_max(
        egui::pos2(full.left(), 72.0),
        egui::pos2(full.right(), full.bottom()),
    );
    ui.allocate_ui_at_rect(area, |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let content_w = (ui.available_width() - 64.0).max(300.0);
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(32.0);
                    ui.vertical(|ui| {
                        ui.set_min_width(content_w);
                        ui.set_max_width(content_w);
                        ui.spacing_mut().item_spacing.y = 16.0;

                        draw_inject_card(ui, cfg, actions);

                        let shown = KILL_FLAGS
                            .iter()
                            .filter(|(k, _)| is_flag_supported(cfg.game, k))
                            .count();
                        let rows = (shown + 1) / 2;
                        let flags_h = 86.0 + rows as f32 * 44.0 + 10.0;
                        draw_flags_card(ui, cfg, flags_h);

                        let wrows = (WEAPONS.len() + 3) / 4;
                        let weapons_h = 84.0 + wrows as f32 * 42.0 + 14.0;
                        draw_weapons_card(ui, cfg, weapons_h);

                        draw_capture_card(ui, cfg);

                        draw_privacy_card(ui, cfg, webhooks, &webhook_file, actions);

                        draw_about_card(ui, cfg, update_status, &shot_dir, actions);

                        ui.add_space(30.0);
                    });
                });
            });
    });
    *cfg != before
}

fn header(ui: &Ui, rect: Rect, title: &str, subtitle: &str) {
    let p = ui.painter();
    p.text(
        egui::pos2(rect.left() + 24.0, rect.top() + 28.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(20.0),
        TEXT,
    );
    p.text(
        egui::pos2(rect.left() + 24.0, rect.top() + 54.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(12.0),
        MUTED,
    );
}

fn input_box(ui: &mut Ui, rect: Rect, hint: &str, value: &mut String) {
    {
        let p = ui.painter();
        p.rect_filled(rect, Rounding::same(14.0), SURFACE_2);
        p.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, BORDER));
    }
    ui.allocate_ui_at_rect(rect.shrink2(egui::vec2(12.0, 9.0)), |ui| {
        ui.add(
            egui::TextEdit::singleline(value)
                .frame(false)
                .hint_text(hint)
                .font(FontId::proportional(13.0))
                .text_color(TEXT)
                .desired_width(f32::INFINITY),
        );
    });
}

fn input_box_multiline(ui: &mut Ui, rect: Rect, hint: &str, value: &mut String) {
    {
        let p = ui.painter();
        p.rect_filled(rect, Rounding::same(14.0), SURFACE_2);
        p.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, BORDER));
    }
    ui.allocate_ui_at_rect(rect.shrink2(egui::vec2(12.0, 8.0)), |ui| {
        ui.add(
            egui::TextEdit::multiline(value)
                .frame(false)
                .hint_text(hint)
                .font(FontId::proportional(12.0))
                .text_color(TEXT)
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
    });
}

fn draw_inject_card(ui: &mut Ui, cfg: &mut Config, actions: &mut Vec<Action>) {
    card(ui, 428.0, |ui, rect| {
        header(
            ui,
            rect,
            "Инжект и игра",
            "Выберите игру и путь к исполняемому файлу. Версия 0.2.",
        );
        let inner_x = rect.left() + 24.0;
        let inner_w = rect.width() - 48.0;

        let seg_y = rect.top() + 78.0;
        let gap = 8.0;
        let seg_w = (inner_w - gap * 2.0) / 3.0;
        let games = [GameKind::Cs16, GameKind::CsGo, GameKind::Cs2];
        for (i, game) in games.iter().enumerate() {
            let r = Rect::from_min_size(
                egui::pos2(inner_x + i as f32 * (seg_w + gap), seg_y),
                egui::vec2(seg_w, 44.0),
            );
            if segment_button(
                ui,
                r,
                &format!("game_{}", game.file_tag()),
                game.label(),
                cfg.game == *game,
            ) {
                if cfg.game != *game {
                    cfg.game = *game;
                    if let Some(detected) = GameKind::detect_from_exe(&cfg.game_path) {
                        if detected != *game && !cfg.game_path.trim().is_empty() {
                            // keep the path as chosen by the user
                        }
                    }
                }
            }
        }

        {
            let p = ui.painter();
            p.text(
                egui::pos2(inner_x, rect.top() + 138.0),
                Align2::LEFT_CENTER,
                "Путь к игре (.exe)",
                FontId::proportional(10.5),
                MUTED_2,
            );
            p.text(
                egui::pos2(inner_x, rect.top() + 212.0),
                Align2::LEFT_CENTER,
                "Ваш ник (для CS 1.6 обязательно, точно как в игре)",
                FontId::proportional(10.5),
                MUTED_2,
            );
        }
        let input_y = rect.top() + 154.0;
        let browse_w = 108.0;
        let path_rect = Rect::from_min_size(
            egui::pos2(inner_x, input_y),
            egui::vec2(inner_w - browse_w - 10.0, 42.0),
        );
        input_box(
            ui,
            path_rect,
            "C:\\Program Files\\...\\cs2.exe",
            &mut cfg.game_path,
        );
        let browse_rect = Rect::from_min_size(
            egui::pos2(path_rect.right() + 10.0, input_y),
            egui::vec2(browse_w, 42.0),
        );
        if draw_button(
            ui,
            browse_rect,
            "browse_game",
            "Обзор",
            BtnKind::SmallSecondary,
            true,
            Some(Icon::Folder),
        ) {
            actions.push(Action::BrowseGamePath);
        }

        let nick_rect = Rect::from_min_size(
            egui::pos2(inner_x, rect.top() + 228.0),
            egui::vec2(300.0_f32.min(inner_w), 42.0),
        );
        input_box(ui, nick_rect, "Ваш ник в игре", &mut cfg.player_nickname);

        let opt_y = rect.top() + 288.0;
        let opt_w = (inner_w - 10.0) / 2.0;
        let gsi_rect = Rect::from_min_size(egui::pos2(inner_x, opt_y), egui::vec2(opt_w, 40.0));
        option_row(
            ui,
            gsi_rect,
            "gsi_enabled",
            "GSI (CS:GO / CS2)",
            &mut cfg.gsi_enabled,
        );
        let log_rect = Rect::from_min_size(
            egui::pos2(inner_x + opt_w + 10.0, opt_y),
            egui::vec2(opt_w, 40.0),
        );
        option_row(
            ui,
            log_rect,
            "log_enabled",
            "Лог CS 1.6",
            &mut cfg.log_watch_enabled,
        );

        let minimize_rect = Rect::from_min_size(
            egui::pos2(inner_x, rect.top() + 336.0),
            egui::vec2(inner_w, 40.0),
        );
        option_row(
            ui,
            minimize_rect,
            "minimize_on_start",
            "Сворачивать лаунчер при запуске (не перекрывает киллфид)",
            &mut cfg.minimize_on_start,
        );

        {
            let p = ui.painter();
            let clip = Rect::from_min_max(
                egui::pos2(inner_x, rect.top() + 384.0),
                egui::pos2(rect.right() - 24.0, rect.bottom() - 8.0),
            );
            p.with_clip_rect(clip).text(
                egui::pos2(clip.left(), rect.top() + 397.0),
                Align2::LEFT_CENTER,
                "GSI ставит конфиг в папку cfg игры; CS 1.6 читается из qconsole.log (-condebug).",
                FontId::proportional(11.0),
                MUTED_2,
            );
        }
    });
}

fn draw_flags_card(ui: &mut Ui, cfg: &mut Config, height: f32) {
    card(ui, height, |ui, rect| {
        header(
            ui,
            rect,
            "Когда делать скриншот",
            "«Любое убийство» перекрывает остальные. Показано только то, что сообщает выбранная игра.",
        );
        let inner_x = rect.left() + 24.0;
        let inner_w = rect.width() - 48.0;
        let gap = 12.0;
        let cell_w = (inner_w - gap) / 2.0;
        let game = cfg.game;
        let shown = KILL_FLAGS
            .iter()
            .filter(|(k, _)| is_flag_supported(game, k));
        for (idx, (key, label)) in shown.enumerate() {
            let row = idx / 2;
            let col = idx % 2;
            let cell = Rect::from_min_size(
                egui::pos2(
                    inner_x + col as f32 * (cell_w + gap),
                    rect.top() + 86.0 + row as f32 * 44.0,
                ),
                egui::vec2(cell_w, 40.0),
            );
            if let Some(flag) = cfg.filters.flag_mut(key) {
                option_row(ui, cell, &format!("flag_{}", key), label, flag);
            }
        }
    });
}

fn draw_weapons_card(ui: &mut Ui, cfg: &mut Config, height: f32) {
    card(ui, height, |ui, rect| {
        header(
            ui,
            rect,
            "Оружие",
            "Доп. условие: снимок сработает на убийство выбранным оружием. Пусто — любое оружие.",
        );
        let inner_x = rect.left() + 24.0;
        let inner_w = rect.width() - 48.0;
        let cols = 4usize;
        let gap = 8.0;
        let cell_w = (inner_w - gap * (cols as f32 - 1.0)) / cols as f32;
        for (idx, (key, label)) in WEAPONS.iter().enumerate() {
            let row = idx / cols;
            let col = idx % cols;
            let cell = Rect::from_min_size(
                egui::pos2(
                    inner_x + col as f32 * (cell_w + gap),
                    rect.top() + 78.0 + row as f32 * 42.0,
                ),
                egui::vec2(cell_w, 36.0),
            );
            let mut selected = cfg.filters.weapons.iter().any(|w| w == key);
            if draw_chip(ui, cell, key, label, &mut selected) {
                if selected {
                    if !cfg.filters.weapons.iter().any(|w| w == key) {
                        cfg.filters.weapons.push((*key).to_string());
                    }
                } else {
                    cfg.filters.weapons.retain(|w| w != key);
                }
            }
        }
    });
}

fn draw_capture_card(ui: &mut Ui, cfg: &mut Config) {
    card(ui, 366.0, |ui, rect| {
        header(
            ui,
            rect,
            "Захват и детектор",
            "Настройки экранного детектора киллфида и задержки снимка. Изменения применяются сразу.",
        );
        let inner_x = rect.left() + 24.0;
        let inner_w = rect.width() - 48.0;
        let gap = 24.0;
        let cell_w = (inner_w - gap) / 2.0;
        let cell_h = 46.0;
        let row_step = 54.0;
        let y0 = rect.top() + 78.0;
        let cell_rect = |row: usize, col: usize| {
            Rect::from_min_size(
                egui::pos2(
                    inner_x + col as f32 * (cell_w + gap),
                    y0 + row as f32 * row_step,
                ),
                egui::vec2(cell_w, cell_h),
            )
        };

        let mut v = cfg.filters.cooldown_ms as f32;
        if slider_f32(
            ui,
            cell_rect(0, 0),
            "cooldown",
            "Кулдаун между снимками",
            &mut v,
            400.0,
            6000.0,
            " мс",
            0,
        ) {
            cfg.filters.cooldown_ms = v.round() as u32;
        }
        let mut v = cfg.filters.delay_ms as f32;
        if slider_f32(
            ui,
            cell_rect(0, 1),
            "delay",
            "Задержка перед снимком",
            &mut v,
            0.0,
            1500.0,
            " мс",
            0,
        ) {
            cfg.filters.delay_ms = v.round() as u32;
        }
        slider_f32(
            ui,
            cell_rect(1, 0),
            "sensitivity",
            "Чувствительность детектора",
            &mut cfg.filters.sensitivity,
            0.1,
            1.0,
            "",
            2,
        );
        if slider_f32(
            ui,
            cell_rect(1, 1),
            "region_x",
            "Область киллфида · X",
            &mut cfg.filters.region_x,
            0.0,
            95.0,
            "%",
            0,
        ) {
            let max_w = 100.0 - cfg.filters.region_x;
            if cfg.filters.region_w > max_w {
                cfg.filters.region_w = max_w.max(2.0);
            }
        }
        slider_f32(
            ui,
            cell_rect(2, 0),
            "region_y",
            "Область киллфида · Y",
            &mut cfg.filters.region_y,
            0.0,
            95.0,
            "%",
            0,
        );
        slider_f32(
            ui,
            cell_rect(2, 1),
            "region_w",
            "Область киллфида · ширина",
            &mut cfg.filters.region_w,
            2.0,
            100.0,
            "%",
            0,
        );
        slider_f32(
            ui,
            cell_rect(3, 0),
            "region_h",
            "Область киллфида · высота",
            &mut cfg.filters.region_h,
            2.0,
            100.0,
            "%",
            0,
        );

        let screen_rect = Rect::from_min_size(
            egui::pos2(inner_x, y0 + 4.0 * row_step),
            egui::vec2(inner_w, 40.0),
        );
        option_row(
            ui,
            screen_rect,
            "screen_detect",
            "Экранный детектор (экспериментально, возможны лишние снимки)",
            &mut cfg.filters.screen_detect,
        );

        {
            let p = ui.painter();
            let clip = Rect::from_min_max(
                egui::pos2(inner_x + cell_w + gap, y0 + 3.0 * row_step + 4.0),
                egui::pos2(rect.right() - 24.0, y0 + 4.0 * row_step - 4.0),
            );
            p.with_clip_rect(clip).text(
                egui::pos2(clip.left(), clip.center().y),
                Align2::LEFT_CENTER,
                "Слайдеры области и чувствительности: только для детектора.",
                FontId::proportional(11.0),
                MUTED_2,
            );
        }
    });
}

fn draw_privacy_card(
    ui: &mut Ui,
    cfg: &mut Config,
    webhooks: &[String],
    webhook_file: &str,
    actions: &mut Vec<Action>,
) {
    card(ui, 372.0, |ui, rect| {
        header(
            ui,
            rect,
            "Приватность",
            "Локальные данные и отправка скриншотов в Discord.",
        );
        let inner_x = rect.left() + 24.0;
        let inner_w = rect.width() - 48.0;
        let opt_rect = Rect::from_min_size(
            egui::pos2(inner_x, rect.top() + 76.0),
            egui::vec2(inner_w, 44.0),
        );
        option_row(
            ui,
            opt_rect,
            "discord_send",
            "Discord Send",
            &mut cfg.filters.discord_send,
        );

        let desc_rect = Rect::from_min_size(
            egui::pos2(inner_x, rect.top() + 128.0),
            egui::vec2(inner_w, 36.0),
        );
        ui.allocate_ui_at_rect(desc_rect, |ui| {
            ui.set_max_width(desc_rect.width());
            ui.label(
                egui::RichText::new(
                    "При включении каждый скриншот отправляется в Discord через вебхук в Embed-блоке с изображением. Вебхуки берутся из встроенных, поля ниже или webhook.txt; в git они не попадают.",
                )
                .size(12.0)
                .color(MUTED),
            );
        });

        {
            let p = ui.painter();
            p.text(
                egui::pos2(inner_x, rect.top() + 174.0),
                Align2::LEFT_CENTER,
                "ВЕБХУКИ DISCORD (ПО ОДНОМУ URL НА СТРОКУ, ХРАНЯТСЯ ЛОКАЛЬНО)",
                FontId::proportional(10.5),
                MUTED_2,
            );
        }
        let wh_rect = Rect::from_min_size(
            egui::pos2(inner_x, rect.top() + 190.0),
            egui::vec2(inner_w, 74.0),
        );
        input_box_multiline(
            ui,
            wh_rect,
            "https://discord.com/api/webhooks/...",
            &mut cfg.webhooks_text,
        );

        {
            let p = ui.painter();
            let clip = Rect::from_min_max(
                egui::pos2(inner_x, rect.top() + 272.0),
                egui::pos2(rect.right() - 24.0, rect.top() + 294.0),
            );
            let (text, color) = if webhooks.is_empty() {
                (format!("Вебхуки не найдены · {}", webhook_file), ERROR)
            } else {
                (
                    format!("Активно вебхуков: {} · {}", webhooks.len(), webhook_file),
                    MUTED,
                )
            };
            p.with_clip_rect(clip).text(
                egui::pos2(clip.left(), clip.center().y),
                Align2::LEFT_CENTER,
                text,
                FontId::proportional(11.5),
                color,
            );
        }

        let reload_rect = Rect::from_min_size(
            egui::pos2(inner_x, rect.top() + 302.0),
            egui::vec2(172.0, 36.0),
        );
        if draw_button(
            ui,
            reload_rect,
            "reload_webhooks",
            "Обновить вебхуки",
            BtnKind::SmallSecondary,
            true,
            Some(Icon::Refresh),
        ) {
            actions.push(Action::ReloadWebhooks);
        }
        let test_rect = Rect::from_min_size(
            egui::pos2(inner_x + 182.0, rect.top() + 302.0),
            egui::vec2(156.0, 36.0),
        );
        let can_test = !webhooks.is_empty() && cfg.filters.discord_send;
        if draw_button(
            ui,
            test_rect,
            "test_discord",
            "Отправить тест",
            BtnKind::SmallPrimary,
            can_test,
            Some(Icon::Play),
        ) {
            actions.push(Action::TestDiscord);
        }
    });
}

fn draw_about_card(
    ui: &mut Ui,
    cfg: &mut Config,
    update_status: &str,
    shot_dir: &str,
    actions: &mut Vec<Action>,
) {
    let _ = cfg;
    card(ui, 170.0, |ui, rect| {
        {
            let p = ui.painter();
            p.text(
                egui::pos2(rect.left() + 24.0, rect.top() + 28.0),
                Align2::LEFT_CENTER,
                "О программе",
                FontId::proportional(20.0),
                TEXT,
            );
            let clip = Rect::from_min_max(
                egui::pos2(rect.left() + 24.0, rect.top() + 48.0),
                egui::pos2(rect.right() - 236.0, rect.bottom() - 10.0),
            );
            let cp = p.with_clip_rect(clip);
            cp.text(
                egui::pos2(clip.left(), rect.top() + 64.0),
                Align2::LEFT_CENTER,
                format!("GoldSrc Launcher {}", version_pill_text()),
                FontId::proportional(15.0),
                TEXT,
            );
            cp.text(
                egui::pos2(clip.left(), rect.top() + 90.0),
                Align2::LEFT_CENTER,
                "Скринфид для CS 1.6, CS:GO и CS2 · сохраняет моменты убийств на диск.",
                FontId::proportional(12.0),
                MUTED,
            );
            cp.text(
                egui::pos2(clip.left(), rect.top() + 114.0),
                Align2::LEFT_CENTER,
                format!("Обновление: {}", update_status),
                FontId::proportional(11.5),
                MUTED_2,
            );
            cp.text(
                egui::pos2(clip.left(), rect.top() + 136.0),
                Align2::LEFT_CENTER,
                format!("Скриншоты: {}", shot_dir),
                FontId::proportional(11.0),
                MUTED_2,
            );
        }
        let btn_w = 196.0;
        let check_rect = Rect::from_min_size(
            egui::pos2(rect.right() - 24.0 - btn_w, rect.top() + 52.0),
            egui::vec2(btn_w, 40.0),
        );
        if draw_button(
            ui,
            check_rect,
            "check_updates_about",
            "Проверить обновления",
            BtnKind::SmallSecondary,
            true,
            Some(Icon::Refresh),
        ) {
            actions.push(Action::CheckUpdates);
        }
        let folder_rect = Rect::from_min_size(
            egui::pos2(rect.right() - 24.0 - btn_w, rect.top() + 100.0),
            egui::vec2(btn_w, 40.0),
        );
        if draw_button(
            ui,
            folder_rect,
            "open_folder_about",
            "Открыть папку",
            BtnKind::SmallSecondary,
            true,
            Some(Icon::Folder),
        ) {
            actions.push(Action::OpenFolder);
        }
    });
}
