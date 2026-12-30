use crate::config::{self, AppPaths};
use crate::engine;
use crate::model::{Config, GameKind, ScreenshotInfo, ToastKind, UiEvent, APP_NAME, APP_VERSION};
use crate::ui::main_view::{self, GalleryItem, MainView};
use crate::ui::settings;
use crate::ui::shell::{self, Toast};
use crate::ui::theme;
use crate::ui::Action;
use egui::{Context, TextureHandle};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Main,
    Settings,
}

struct ActiveSession {
    stop: Arc<AtomicBool>,
}

pub struct LauncherApp {
    paths: AppPaths,
    cfg: Config,
    shared: Arc<RwLock<Config>>,
    tx: Sender<UiEvent>,
    rx: Receiver<UiEvent>,
    session: Option<ActiveSession>,
    running: bool,
    status_text: String,
    session_map: Option<String>,
    session_player: Option<String>,
    update_status: String,
    webhooks: Vec<String>,
    gallery: Vec<GalleryItem>,
    total_screenshots: usize,
    view: View,
    beta_modal: bool,
    toasts: Vec<Toast>,
}

impl LauncherApp {
    pub fn new(cc: &eframe::CreationContext<'_>, paths: AppPaths) -> Self {
        let cfg = config::load_config(&paths);
        theme::apply_style(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        let webhooks = config::load_webhooks(&cfg);
        let shared = Arc::new(RwLock::new(cfg.clone()));
        let shot_dir = paths.screenshot_dir(&cfg);
        let (gallery, total_screenshots) = load_gallery(&cc.egui_ctx, &shot_dir);
        let beta_modal = !cfg.beta_seen;
        spawn_update_check(tx.clone());
        Self {
            paths,
            cfg,
            shared,
            tx,
            rx,
            session: None,
            running: false,
            status_text: "Готов к запуску".to_string(),
            session_map: None,
            session_player: None,
            update_status: "Проверка обновлений…".to_string(),
            webhooks,
            gallery,
            total_screenshots,
            view: View::Main,
            beta_modal,
            toasts: Vec::new(),
        }
    }

    fn sync_config(&self) {
        if let Ok(mut guard) = self.shared.write() {
            *guard = self.cfg.clone();
        }
    }

    fn persist(&mut self) {
        self.sync_config();
        if let Err(e) = config::save_config(&self.paths, &self.cfg) {
            self.push_toast(
                format!("Не удалось сохранить настройки: {e}"),
                ToastKind::Error,
            );
        }
    }

    fn push_toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        self.toasts.push(Toast {
            text: text.into(),
            kind,
            created: Instant::now(),
        });
        if self.toasts.len() > 6 {
            self.toasts.remove(0);
        }
    }

    fn start_session(&mut self, ctx: &Context) {
        if self.running {
            return;
        }
        self.sync_config();
        let stop = Arc::new(AtomicBool::new(false));
        self.session = Some(ActiveSession { stop: stop.clone() });
        self.running = true;
        self.status_text = "Подготовка к запуску…".to_string();
        self.session_map = None;
        self.session_player = None;
        engine::start_session(
            self.shared.clone(),
            self.paths.clone(),
            self.tx.clone(),
            stop,
            ctx.clone(),
        );
    }

    fn stop_session(&mut self) {
        if let Some(session) = &self.session {
            session.stop.store(true, Ordering::SeqCst);
        }
        self.status_text = "Остановка…".to_string();
    }

    fn handle_event(&mut self, ev: UiEvent, ctx: &Context) {
        match ev {
            UiEvent::Status { text, running } => {
                self.status_text = text;
                if let Some(r) = running {
                    self.running = r;
                    if !r {
                        self.session = None;
                    }
                }
            }
            UiEvent::Screenshot(info) => {
                let texture = info
                    .thumb
                    .as_ref()
                    .map(|t| theme::make_texture(ctx, &format!("shot_{}", info.filename), t));
                self.total_screenshots += 1;
                self.gallery.insert(0, GalleryItem { info, texture });
                self.gallery.truncate(8);
            }
            UiEvent::Toast { text, kind } => self.push_toast(text, kind),
            UiEvent::UpdateStatus(s) => self.update_status = s,
            UiEvent::SessionMeta { map, player } => {
                self.session_map = map;
                self.session_player = player;
            }
        }
    }

    fn handle_action(&mut self, action: Action, ctx: &Context) {
        match action {
            Action::StartSession => {
                self.start_session(ctx);
                if self.cfg.minimize_on_start {
                    // Otherwise the launcher can cover the killfeed and get
                    // captured into the game screenshots.
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
            }
            Action::StopSession => self.stop_session(),
            Action::ToggleSettings => {
                self.view = if self.view == View::Settings {
                    View::Main
                } else {
                    View::Settings
                };
            }
            Action::BrowseGamePath => {
                let mut dialog = rfd::FileDialog::new().add_filter("Исполняемый файл", &["exe"]);
                if let Ok(cwd) = std::env::current_dir() {
                    dialog = dialog.set_directory(cwd);
                }
                if let Some(path) = dialog.pick_file() {
                    let s = path.display().to_string();
                    if let Some(game) = GameKind::detect_from_exe(&s) {
                        self.cfg.game = game;
                    }
                    self.cfg.game_path = s;
                    self.persist();
                    self.push_toast("Путь к игре сохранён", ToastKind::Success);
                }
            }
            Action::ReloadWebhooks => {
                self.webhooks = config::load_webhooks(&self.cfg);
                if self.webhooks.is_empty() {
                    self.push_toast(
                        "Вебхуки не найдены: вставьте URL в настройках или положите webhook.txt",
                        ToastKind::Error,
                    );
                } else {
                    self.push_toast(
                        format!("Загружено вебхуков: {}", self.webhooks.len()),
                        ToastKind::Success,
                    );
                }
            }
            Action::TestDiscord => {
                if self.webhooks.is_empty() {
                    self.push_toast(
                        "Сначала положите webhook.txt рядом с программой",
                        ToastKind::Error,
                    );
                    return;
                }
                let webhooks = self.webhooks.clone();
                let tx = self.tx.clone();
                let ctx2 = ctx.clone();
                thread::spawn(move || {
                    let ev = match crate::discord::send_test(&webhooks) {
                        Ok(()) => UiEvent::Toast {
                            text: "Тестовое сообщение отправлено в Discord".to_string(),
                            kind: ToastKind::Success,
                        },
                        Err(e) => UiEvent::Toast {
                            text: format!("Discord: {e}"),
                            kind: ToastKind::Error,
                        },
                    };
                    let _ = tx.send(ev);
                    ctx2.request_repaint();
                });
            }
            Action::CheckUpdates => {
                self.update_status = "Проверяю обновления…".to_string();
                spawn_update_check(self.tx.clone());
            }
            Action::OpenFolder => {
                let dir = self.paths.screenshot_dir(&self.cfg);
                let _ = std::fs::create_dir_all(&dir);
                let _ = Command::new("explorer").arg(&dir).spawn();
            }
            Action::OpenScreenshot(path) => {
                let _ = Command::new("explorer").arg(&path).spawn();
            }
            Action::DismissBeta => {
                self.beta_modal = false;
                self.cfg.beta_seen = true;
                self.persist();
            }
        }
    }
}

impl Drop for LauncherApp {
    fn drop(&mut self) {
        if let Some(session) = &self.session {
            session.stop.store(true, Ordering::SeqCst);
        }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        while let Ok(ev) = self.rx.try_recv() {
            self.handle_event(ev, ctx);
        }

        let mut actions: Vec<Action> = Vec::new();
        let mut pending_cfg: Option<Config> = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                {
                    let p = ui.painter();
                    p.circle_filled(
                        egui::pos2(full.right() - 80.0, full.top() + 20.0),
                        300.0,
                        egui::Color32::from_rgba_unmultiplied(123, 41, 72, 14),
                    );
                    p.circle_filled(
                        egui::pos2(full.left() + 30.0, full.bottom() + 10.0),
                        220.0,
                        egui::Color32::from_rgba_unmultiplied(232, 192, 122, 5),
                    );
                }
                shell::draw_topbar(ui, ctx, self.view == View::Settings, &mut actions);
                match self.view {
                    View::Main => {
                        let data = MainView {
                            cfg: &self.cfg,
                            running: self.running,
                            status_text: &self.status_text,
                            session_map: self.session_map.as_deref(),
                            session_player: self.session_player.as_deref(),
                            update_status: &self.update_status,
                            webhooks_count: self.webhooks.len(),
                            gallery: &self.gallery,
                            total_screenshots: self.total_screenshots,
                        };
                        main_view::draw_main(ui, ctx, &data, &mut actions);
                    }
                    View::Settings => {
                        let mut cfg = self.cfg.clone();
                        let changed = settings::draw_settings_ui(
                            ui,
                            ctx,
                            &mut cfg,
                            &self.webhooks,
                            &self.update_status,
                            &self.paths,
                            &mut actions,
                        );
                        if changed {
                            pending_cfg = Some(cfg);
                        }
                    }
                }
                shell::draw_toasts(ui, &mut self.toasts, ctx);
            });

        if self.beta_modal {
            shell::draw_beta_modal(ctx, &mut actions);
        }
        if let Some(cfg) = pending_cfg {
            if cfg != self.cfg {
                let webhooks_changed = cfg.webhooks_text != self.cfg.webhooks_text
                    || cfg.webhooks_file != self.cfg.webhooks_file;
                self.cfg = cfg;
                self.persist();
                if webhooks_changed {
                    self.webhooks = config::load_webhooks(&self.cfg);
                }
            }
        }
        for action in actions {
            self.handle_action(action, ctx);
        }

        if self.running {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else if !self.toasts.is_empty() || self.beta_modal {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }
}

fn load_gallery(ctx: &Context, dir: &Path) -> (Vec<GalleryItem>, usize) {
    let mut files: Vec<(std::time::SystemTime, std::path::PathBuf)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            let ok = p
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.starts_with("GoldSrc_") && s.to_ascii_lowercase().ends_with(".png"))
                .unwrap_or(false);
            if !ok {
                continue;
            }
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            files.push((modified, p));
        }
    }
    let total = files.len();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let mut items = Vec::new();
    for (modified, path) in files.into_iter().take(6) {
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("screenshot.png")
            .to_string();
        let (game, slug) = match theme::parse_screenshot_filename(&filename) {
            Some(v) => v,
            None => (GameKind::Cs2, "kill".to_string()),
        };
        let (title, headshot, weapon) = theme::title_from_slug(&slug);
        let dt: chrono::DateTime<chrono::Local> = modified.into();
        let time = dt.format("%d.%m.%Y %H:%M:%S").to_string();
        let thumb = engine::thumb_from_path(&path);
        let texture = thumb
            .as_ref()
            .map(|t| theme::make_texture(ctx, &format!("gallery_{filename}"), t));
        let info = ScreenshotInfo {
            path: path.display().to_string(),
            filename,
            game,
            title,
            headshot,
            weapon,
            killer: None,
            victim: None,
            map: None,
            source: "Архив".to_string(),
            time,
            discord: false,
            thumb,
        };
        items.push(GalleryItem { info, texture });
    }
    (items, total)
}

fn spawn_update_check(tx: Sender<UiEvent>) {
    thread::spawn(move || {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(8))
            .build();
        let msg = match agent
            .get("https://api.github.com/repos/JunDevX/GoldSrc-Launcher/releases/latest")
            .set("User-Agent", "GoldSrcLauncher")
            .call()
        {
            Ok(resp) => {
                let value: serde_json::Value = resp.into_json().unwrap_or(serde_json::Value::Null);
                let tag = value
                    .get("tag_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim_start_matches('v')
                    .to_string();
                if tag.is_empty() {
                    format!(
                        "Релизов пока нет · установлена версия v{} (beta)",
                        APP_VERSION
                    )
                } else if version_greater(&tag, APP_VERSION) {
                    format!("Доступна версия v{} · установлена v{}", tag, APP_VERSION)
                } else {
                    format!("Установлена последняя версия v{}", APP_VERSION)
                }
            }
            Err(ureq::Error::Status(404, _)) => {
                format!(
                    "Релизов пока нет · установлена версия v{} (beta)",
                    APP_VERSION
                )
            }
            Err(_) => "Не удалось проверить обновления".to_string(),
        };
        let _ = tx.send(UiEvent::UpdateStatus(msg));
    });
}

fn version_greater(candidate: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let a = parse(candidate);
    let b = parse(current);
    for i in 0..a.len().max(b.len()) {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

#[allow(dead_code)]
fn app_name() -> &'static str {
    APP_NAME
}
