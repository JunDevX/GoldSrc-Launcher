use crate::capture::{self, WindowInfo};
use crate::config::{self, AppPaths};
use crate::detector::{
    parse_cs16_console_line, parse_cs16_kill_line, GsiTracker, ScreenWatcher,
};
use crate::discord;
use crate::model::{
    describe_event, slug_for_event, Config, Filters, GameKind, KillEvent, ScreenshotInfo, Thumb,
    ToastKind, UiEvent,
};
use egui::Context;
use image::RgbaImage;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const GSI_CFG: &str = r#""GoldSrc Launcher Integration"
{
  "uri" "http://127.0.0.1:32145"
  "timeout" "5.0"
  "buffer" "0.1"
  "throttle" "0.1"
  "heartbeat" "10.0"
  "data"
  {
    "provider" "1"
    "map" "1"
    "round" "1"
    "player_id" "1"
    "player_state" "1"
    "player_weapons" "1"
  }
}
"#;

pub fn start_session(
    shared: Arc<RwLock<Config>>,
    paths: AppPaths,
    tx: Sender<UiEvent>,
    stop: Arc<AtomicBool>,
    ctx: Context,
) {
    thread::spawn(move || {
        run_session(shared, paths, tx, stop, ctx);
    });
}

fn read_cfg(shared: &Arc<RwLock<Config>>) -> Config {
    match shared.read() {
        Ok(g) => g.clone(),
        Err(p) => p.into_inner().clone(),
    }
}

fn emit(tx: &Sender<UiEvent>, ctx: &Context, ev: UiEvent) {
    let _ = tx.send(ev);
    ctx.request_repaint();
}

fn status(tx: &Sender<UiEvent>, ctx: &Context, text: impl Into<String>, running: Option<bool>) {
    emit(
        tx,
        ctx,
        UiEvent::Status {
            text: text.into(),
            running,
        },
    );
}

fn toast(tx: &Sender<UiEvent>, ctx: &Context, text: impl Into<String>, kind: ToastKind) {
    emit(
        tx,
        ctx,
        UiEvent::Toast {
            text: text.into(),
            kind,
        },
    );
}

fn run_session(
    shared: Arc<RwLock<Config>>,
    paths: AppPaths,
    tx: Sender<UiEvent>,
    stop: Arc<AtomicBool>,
    ctx: Context,
) {
    let cfg0 = read_cfg(&shared);
    let game = cfg0.game;
    let shot_dir = paths.screenshot_dir(&cfg0);
    let _ = fs::create_dir_all(&shot_dir);

    status(&tx, &ctx, "Подготовка к запуску…", Some(true));

    let mut win = capture::find_game_window(game);
    if game == GameKind::Cs16 && cfg0.player_nickname.trim().is_empty() {
        toast(
            &tx,
            &ctx,
            "Впишите свой ник в настройках, иначе киллы CS 1.6 не определить",
            ToastKind::Error,
        );
    }
    if cfg0.game_path.trim().is_empty() {
        toast(
            &tx,
            &ctx,
            "Укажите путь к игре в настройках: без него киллы не определяются",
            ToastKind::Error,
        );
    } else if win.is_some() && game == GameKind::Cs16 {
        toast(
            &tx,
            &ctx,
            "Игра уже открыта: убедитесь, что в параметрах запуска есть -condebug",
            ToastKind::Info,
        );
    }
    if win.is_none() {
        let raw_path = cfg0.game_path.trim().to_string();
        let path = PathBuf::from(&raw_path);
        if raw_path.is_empty() || !path.is_file() {
            toast(
                &tx,
                &ctx,
                "Укажите путь к .exe игры в настройках",
                ToastKind::Error,
            );
            status(&tx, &ctx, "Нужно указать путь к игре", Some(false));
            return;
        }
        if cfg0.gsi_enabled && game != GameKind::Cs16 {
            match install_gsi_config(game, &raw_path) {
                Ok(_) => toast(
                    &tx,
                    &ctx,
                    "GSI-конфиг установлен. Перезапустите игру, если она уже была открыта.",
                    ToastKind::Info,
                ),
                Err(e) => toast(
                    &tx,
                    &ctx,
                    format!("GSI-конфиг не установлен: {e}"),
                    ToastKind::Info,
                ),
            }
        }
        status(&tx, &ctx, format!("Запуск {}…", game.label()), Some(true));
        let dir = path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut cmd = Command::new(&path);
        cmd.current_dir(&dir);
        if game == GameKind::Cs16 {
            // Enable the GoldSrc server log so headshot/weapon details can be
            // read from cstrike/logs when playing a local/listen server.
            // -condebug writes the client console (with death notices) to qconsole.log.
            let is_hl = path
                .file_name()
                .map(|n| n.eq_ignore_ascii_case("hl.exe"))
                .unwrap_or(false);
            if is_hl {
                cmd.args(["-game", "cstrike"]);
            }
            cmd.args(["-condebug", "+log", "on", "+mp_logfile", "1"]);
        }
        if let Err(e) = cmd.spawn() {
            toast(
                &tx,
                &ctx,
                format!("Не удалось запустить игру: {e}"),
                ToastKind::Error,
            );
            status(&tx, &ctx, "Ошибка запуска игры", Some(false));
            return;
        }
        let wait_start = Instant::now();
        loop {
            if stop.load(Ordering::SeqCst) {
                status(&tx, &ctx, "Готов к запуску", Some(false));
                return;
            }
            if let Some(w) = capture::find_game_window(game) {
                win = Some(w);
                break;
            }
            if wait_start.elapsed() > Duration::from_secs(35) {
                toast(
                    &tx,
                    &ctx,
                    "Игра не открыла окно за 35 секунд",
                    ToastKind::Error,
                );
                status(&tx, &ctx, "Окно игры не найдено", Some(false));
                return;
            }
            status(
                &tx,
                &ctx,
                format!("Ожидание окна {}…", game.label()),
                Some(true),
            );
            thread::sleep(Duration::from_millis(500));
        }
    } else if cfg0.gsi_enabled && game != GameKind::Cs16 && !cfg0.game_path.trim().is_empty() {
        let _ = install_gsi_config(game, &cfg0.game_path);
    }

    let mut win: WindowInfo = match win {
        Some(w) => w,
        None => {
            status(&tx, &ctx, "Окно игры не найдено", Some(false));
            return;
        }
    };

    let mut gsi: Option<GsiServer> = if game != GameKind::Cs16 && cfg0.gsi_enabled {
        GsiServer::start(32145)
    } else {
        None
    };
    if game != GameKind::Cs16 && cfg0.gsi_enabled && gsi.is_none() {
        toast(
            &tx,
            &ctx,
            "Порт GSI 32145 занят — GSI недоступен",
            ToastKind::Info,
        );
    }
    let mut log_tailer: Option<LogTailer> = if game == GameKind::Cs16 && cfg0.log_watch_enabled {
        Some(LogTailer::new(false))
    } else {
        None
    };
    let mut console_tailer: Option<LogTailer> =
        if game == GameKind::Cs16 && cfg0.log_watch_enabled {
            Some(LogTailer::new(true))
        } else {
            None
        };

    let mut screen = ScreenWatcher::new();
    let mut last_event_at: Option<Instant> = None;
    let mut last_capture_at: Option<Instant> = None;
    let mut missing_since: Option<Instant> = None;
    let mut meta_map: Option<String> = None;
    let mut meta_player: Option<String> = None;
    let mut last_status = String::new();

    status(
        &tx,
        &ctx,
        format!("{} · подключение к экрану…", game.label()),
        Some(true),
    );

    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let cfg = read_cfg(&shared);

        match capture::find_game_window(cfg.game) {
            Some(w) => {
                win = w;
                missing_since = None;
            }
            None => {
                let since = *missing_since.get_or_insert_with(Instant::now);
                if since.elapsed() > Duration::from_secs(7) {
                    toast(&tx, &ctx, "Игра закрыта", ToastKind::Info);
                    status(&tx, &ctx, "Игра не найдена", Some(false));
                    return;
                }
                thread::sleep(Duration::from_millis(150));
                continue;
            }
        }

        let now = Instant::now();

        if let Some(server) = gsi.as_mut() {
            let events = server.poll();
            let mut meta_changed = false;
            if server.tracker.map != meta_map {
                meta_map = server.tracker.map.clone();
                meta_changed = true;
            }
            if server.tracker.player != meta_player {
                meta_player = server.tracker.player.clone();
                meta_changed = true;
            }
            if meta_changed {
                emit(
                    &tx,
                    &ctx,
                    UiEvent::SessionMeta {
                        map: meta_map.clone(),
                        player: meta_player.clone(),
                    },
                );
            }
            for ev in events {
                last_event_at = Some(now);
                handle_event(
                    &ev,
                    &cfg,
                    &win,
                    &paths,
                    &tx,
                    &ctx,
                    &meta_map,
                    &meta_player,
                    &mut last_capture_at,
                    now,
                );
            }
        }

        for tailer in [console_tailer.as_mut(), log_tailer.as_mut()]
            .into_iter()
            .flatten()
        {
            let events = tailer.poll(&cfg);
            for ev in events {
                last_event_at = Some(now);
                handle_event(
                    &ev,
                    &cfg,
                    &win,
                    &paths,
                    &tx,
                    &ctx,
                    &meta_map,
                    &meta_player,
                    &mut last_capture_at,
                    now,
                );
            }
        }

        let screen_ready = last_event_at
            .map(|t| now.duration_since(t) > Duration::from_millis(900))
            .unwrap_or(true);
        if screen_ready && cfg.filters.screen_detect {
            if let Some((rx, ry, rw, rh)) = killfeed_roi(&win, &cfg.filters) {
                if let Some(img) = capture::capture_rect(rx, ry, rw, rh) {
                    if screen.observe(&img, &cfg.filters, now) {
                        last_event_at = Some(now);
                        let ev = KillEvent::any_kill("Анализ киллфида");
                        handle_event(
                            &ev,
                            &cfg,
                            &win,
                            &paths,
                            &tx,
                            &ctx,
                            &meta_map,
                            &meta_player,
                            &mut last_capture_at,
                            now,
                        );
                    }
                }
            }
        } else {
            // Do not compare frames across the suppression window: that would
            // look like a large sudden change and create a duplicate capture.
            screen.reset();
        }

        let desired = if cfg.game == GameKind::Cs16 {
            "CS 1.6 · слежу за вашими киллами".to_string()
        } else {
            format!("{} · слежу за вашими киллами", cfg.game.label())
        };
        if last_status != desired {
            last_status = desired.clone();
            status(&tx, &ctx, desired, Some(true));
        }

        thread::sleep(Duration::from_millis(120));
    }

    status(&tx, &ctx, "Готов к запуску", Some(false));
}

#[allow(clippy::too_many_arguments)]
fn handle_event(
    ev: &KillEvent,
    cfg: &Config,
    win: &WindowInfo,
    paths: &AppPaths,
    tx: &Sender<UiEvent>,
    ctx: &Context,
    map: &Option<String>,
    player: &Option<String>,
    last_capture_at: &mut Option<Instant>,
    now: Instant,
) {
    if !cfg.filters.matches(&ev.flags, ev.weapon.as_deref()) {
        return;
    }
    if let Some(t) = *last_capture_at {
        if now.duration_since(t) < Duration::from_millis(500) {
            return;
        }
    }
    *last_capture_at = Some(now);
    take_screenshot(ev, cfg, win, paths, tx, ctx, map, player);
}

fn take_screenshot(
    ev: &KillEvent,
    cfg: &Config,
    win: &WindowInfo,
    paths: &AppPaths,
    tx: &Sender<UiEvent>,
    ctx: &Context,
    map: &Option<String>,
    player: &Option<String>,
) {
    if cfg.filters.delay_ms > 0 {
        thread::sleep(Duration::from_millis(cfg.filters.delay_ms.min(3000) as u64));
    }
    let img = match capture::capture_rect(win.x, win.y, win.width, win.height) {
        Some(i) => i,
        None => {
            toast(tx, ctx, "Не удалось снять экран игры", ToastKind::Error);
            return;
        }
    };
    let dir = paths.screenshot_dir(cfg);
    if let Err(e) = fs::create_dir_all(&dir) {
        toast(
            tx,
            ctx,
            format!("Не удалось создать папку скриншотов: {e}"),
            ToastKind::Error,
        );
        return;
    }
    let now_local = chrono::Local::now();
    let stamp = now_local.format("%Y-%m-%d_%H-%M-%S").to_string();
    let readable_time = now_local.format("%d.%m.%Y %H:%M:%S").to_string();
    let reason = describe_event(&ev.flags, ev.weapon.as_deref());
    let slug = slug_for_event(&ev.flags, ev.weapon.as_deref());
    let tag = cfg.game.file_tag();

    let mut filename = format!("GoldSrc_{tag}_{stamp}_{slug}.png");
    let mut path = dir.join(&filename);
    let mut counter = 1;
    while path.exists() {
        filename = format!("GoldSrc_{tag}_{stamp}_{slug}_{counter}.png");
        path = dir.join(&filename);
        counter += 1;
    }
    if let Err(e) = img.save(&path) {
        toast(
            tx,
            ctx,
            format!("Не удалось сохранить скриншот: {e}"),
            ToastKind::Error,
        );
        return;
    }

    let thumb = make_thumbnail(&img, 480);
    let info = ScreenshotInfo {
        path: path.display().to_string(),
        filename: filename.clone(),
        game: cfg.game,
        title: reason.clone(),
        headshot: ev.headshot,
        weapon: ev.weapon.clone(),
        killer: ev.killer.clone().or_else(|| player.clone()),
        victim: ev.victim.clone(),
        map: map.clone(),
        source: ev.source.clone(),
        time: readable_time,
        discord: cfg.filters.discord_send,
        thumb,
    };

    emit(tx, ctx, UiEvent::Screenshot(info.clone()));
    toast(
        tx,
        ctx,
        format!("Скриншот сохранён: {reason}"),
        ToastKind::Success,
    );

    if cfg.filters.discord_send {
        let webhooks = config::load_webhooks(cfg);
        if webhooks.is_empty() {
            toast(
                tx,
                ctx,
                "Discord Send включён, но webhook.txt не найден",
                ToastKind::Error,
            );
        } else {
            let tx2 = tx.clone();
            let ctx2 = ctx.clone();
            let info2 = info.clone();
            let path2 = path.clone();
            let filename2 = filename.clone();
            thread::spawn(
                move || match discord::send_screenshot(&webhooks, &info2, &path2) {
                    Ok(()) => toast(
                        &tx2,
                        &ctx2,
                        format!("Отправлено в Discord: {filename2}"),
                        ToastKind::Success,
                    ),
                    Err(e) => toast(&tx2, &ctx2, format!("Discord: {e}"), ToastKind::Error),
                },
            );
        }
    }
}

pub fn make_thumbnail(img: &RgbaImage, max_w: u32) -> Option<Thumb> {
    if img.width() == 0 || img.height() == 0 {
        return None;
    }
    let thumb = if img.width() > max_w {
        let h = ((img.height() as u64 * max_w as u64) / img.width() as u64).max(1) as u32;
        image::imageops::resize(img, max_w, h, image::imageops::FilterType::Triangle)
    } else {
        img.clone()
    };
    Some(Thumb {
        width: thumb.width(),
        height: thumb.height(),
        rgba: thumb.into_raw(),
    })
}

pub fn thumb_from_path(path: &Path) -> Option<Thumb> {
    let img = image::open(path).ok()?.to_rgba8();
    make_thumbnail(&img, 480)
}

fn killfeed_roi(win: &WindowInfo, f: &Filters) -> Option<(i32, i32, i32, i32)> {
    if win.width <= 0 || win.height <= 0 {
        return None;
    }
    let x_pct = f.region_x.clamp(0.0, 95.0);
    let y_pct = f.region_y.clamp(0.0, 95.0);
    let w_pct = f.region_w.clamp(2.0, 100.0 - x_pct);
    let h_pct = f.region_h.clamp(2.0, 100.0 - y_pct);
    let x = win.x + (win.width as f32 * x_pct / 100.0) as i32;
    let y = win.y + (win.height as f32 * y_pct / 100.0) as i32;
    let w = (win.width as f32 * w_pct / 100.0).round().max(16.0) as i32;
    let h = (win.height as f32 * h_pct / 100.0).round().max(16.0) as i32;
    Some((x, y, w, h))
}

fn install_gsi_config(game: GameKind, game_path: &str) -> Result<PathBuf, String> {
    if game == GameKind::Cs16 {
        return Err("GSI не поддерживается для CS 1.6".to_string());
    }
    let path = Path::new(game_path.trim());
    let mut dir = path.parent();
    while let Some(d) = dir {
        let candidates: Vec<PathBuf> = match game {
            GameKind::Cs2 => vec![
                d.join("game").join("csgo").join("cfg"),
                d.join("csgo").join("cfg"),
            ],
            GameKind::CsGo => vec![
                d.join("csgo").join("cfg"),
                d.join("game").join("csgo").join("cfg"),
            ],
            GameKind::Cs16 => Vec::new(),
        };
        for c in candidates {
            if c.is_dir() {
                let file = c.join("gamestate_integration_goldsrc_launcher.cfg");
                fs::write(&file, GSI_CFG).map_err(|e| e.to_string())?;
                return Ok(file);
            }
        }
        dir = d.parent();
    }
    Err("не найдена папка cfg игры".to_string())
}

struct LogTailer {
    console: bool,
    current: Option<PathBuf>,
    pos: u64,
    carry: String,
    last_scan: Option<Instant>,
}

impl LogTailer {
    fn new(console: bool) -> Self {
        Self {
            console,
            current: None,
            pos: 0,
            carry: String::new(),
            last_scan: None,
        }
    }

    fn poll(&mut self, cfg: &Config) -> Vec<KillEvent> {
        let mut events = Vec::new();
        let now = Instant::now();
        let scan_due = self
            .last_scan
            .map(|t| now.duration_since(t) > Duration::from_secs(2))
            .unwrap_or(true);
        if scan_due {
            self.last_scan = Some(now);
            let newest = if self.console {
                find_console_log(cfg)
            } else {
                newest_cs16_log(cfg)
            };
            match &newest {
                Some(p) if self.current.as_ref() != Some(p) => {
                    self.current = Some(p.clone());
                    self.pos = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                    self.carry.clear();
                }
                None => {
                    self.current = None;
                    self.pos = 0;
                }
                _ => {}
            }
        }
        let path = match &self.current {
            Some(p) => p.clone(),
            None => return events,
        };
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(_) => {
                self.current = None;
                return events;
            }
        };
        let len = meta.len();
        if len < self.pos {
            self.pos = 0;
            self.carry.clear();
        }
        if len == self.pos {
            return events;
        }
        let mut file = match File::open(&path) {
            Ok(f) => f,
            Err(_) => return events,
        };
        if file.seek(SeekFrom::Start(self.pos)).is_err() {
            return events;
        }
        let mut bytes = Vec::new();
        if file.read_to_end(&mut bytes).is_err() {
            return events;
        }
        self.pos = len;
        self.carry.push_str(&String::from_utf8_lossy(&bytes));
        let mut complete = Vec::new();
        while let Some(idx) = self.carry.find('\n') {
            let line = self.carry[..idx].trim_end_matches('\r').to_string();
            self.carry.drain(..=idx);
            complete.push(line);
        }
        if self.carry.len() > 8192 {
            self.carry.clear();
        }
        for line in complete {
            let found = if self.console {
                parse_cs16_console_line(&line, &cfg.player_nickname)
            } else {
                parse_cs16_kill_line(&line).filter(|ev| check_nickname(ev, cfg))
            };
            events.extend(found);
        }
        events
    }
}

fn check_nickname(ev: &KillEvent, cfg: &Config) -> bool {
    let nick = cfg.player_nickname.trim().to_lowercase();
    if nick.is_empty() {
        return false;
    }
    ev.killer
        .as_deref()
        .map(|k| k.to_lowercase() == nick)
        .unwrap_or(false)
}

fn find_console_log(cfg: &Config) -> Option<PathBuf> {
    let raw = cfg.game_path.trim();
    if raw.is_empty() {
        return None;
    }
    Path::new(raw)
        .ancestors()
        .skip(1)
        .take(3)
        .flat_map(|dir| {
            ["", "cstrike", "cstrike_russian"]
                .iter()
                .map(move |sub| dir.join(sub).join("qconsole.log"))
        })
        .filter_map(|p| {
            let modified = fs::metadata(&p).and_then(|m| m.modified()).ok()?;
            Some((modified, p))
        })
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, p)| p)
}

fn newest_cs16_log(cfg: &Config) -> Option<PathBuf> {
    let path = Path::new(cfg.game_path.trim());
    if cfg.game_path.trim().is_empty() {
        return None;
    }
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for ancestor in path.ancestors().skip(1).take(3) {
        for sub in [
            "cstrike/logs",
            "cstrike_russian/logs",
            "cstrike_beta/logs",
            "logs",
        ] {
            let dir = ancestor.join(sub);
            let rd = match fs::read_dir(&dir) {
                Ok(r) => r,
                Err(_) => continue,
            };
            for entry in rd.flatten() {
                let p = entry.path();
                let is_log = p
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("log"))
                    .unwrap_or(false);
                if !is_log {
                    continue;
                }
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
                    best = Some((modified, p));
                }
            }
        }
    }
    best.map(|(_, p)| p)
}

struct GsiServer {
    listener: TcpListener,
    tracker: GsiTracker,
}

impl GsiServer {
    fn start(port: u16) -> Option<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port)).ok()?;
        listener.set_nonblocking(true).ok()?;
        Some(Self {
            listener,
            tracker: GsiTracker::new(),
        })
    }

    fn poll(&mut self) -> Vec<KillEvent> {
        let mut events = Vec::new();
        loop {
            match self.listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
                    let mut buf: Vec<u8> = Vec::new();
                    let mut tmp = [0u8; 4096];
                    let mut expected_total: Option<usize> = None;
                    loop {
                        match stream.read(&mut tmp) {
                            Ok(0) => break,
                            Ok(n) => {
                                buf.extend_from_slice(&tmp[..n]);
                                if expected_total.is_none() {
                                    if let Some(hdr_end) = find_header_end(&buf) {
                                        let cl = parse_content_length(&buf[..hdr_end]).unwrap_or(0);
                                        expected_total = Some(hdr_end + 4 + cl);
                                    }
                                }
                                if let Some(total) = expected_total {
                                    if buf.len() >= total {
                                        break;
                                    }
                                }
                                if buf.len() > 4 * 1024 * 1024 {
                                    break;
                                }
                            }
                            Err(ref e)
                                if e.kind() == std::io::ErrorKind::WouldBlock
                                    || e.kind() == std::io::ErrorKind::TimedOut =>
                            {
                                break;
                            }
                            Err(_) => break,
                        }
                    }
                    if let Some(hdr_end) = find_header_end(&buf) {
                        let body = &buf[hdr_end + 4..];
                        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) {
                            if let Some(ev) = self.tracker.handle(&value) {
                                events.push(ev);
                            }
                        }
                    }
                    let _ = stream.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK",
                    );
                    let _ = stream.flush();
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        events
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_content_length(headers: &[u8]) -> Option<usize> {
    let text = String::from_utf8_lossy(headers);
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("content-length:") {
            return rest.trim().parse::<usize>().ok();
        }
    }
    None
}
