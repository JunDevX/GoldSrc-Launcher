use crate::model::GameKind;
use image::RgbaImage;
use std::mem::size_of;
use std::ptr;
use winapi::shared::minwindef::{BOOL, DWORD, LPARAM, TRUE, UINT};
use winapi::shared::windef::{HBITMAP, HDC, HGDIOBJ, HWND, POINT, RECT};
use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
use winapi::um::tlhelp32::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use winapi::um::wingdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits,
    SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use winapi::um::winuser::{
    ClientToScreen, EnumWindows, GetClassNameW, GetClientRect, GetDC, GetWindowTextW,
    GetWindowThreadProcessId, IsWindowVisible, ReleaseDC, SetProcessDPIAware,
};

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub pid: u32,
    pub exe: String,
    pub title: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub fn init_dpi_awareness() {
    unsafe {
        SetProcessDPIAware();
    }
}

pub fn find_game_window(game: GameKind) -> Option<WindowInfo> {
    let targets = game.exe_names();
    let mut best: Option<WindowInfo> = None;
    for (pid, exe) in list_processes() {
        if !targets.iter().any(|t| t.eq_ignore_ascii_case(&exe)) {
            continue;
        }
        if let Some(info) = find_window_for_process(pid, &exe) {
            let area = info.width as i64 * info.height as i64;
            let best_area = best
                .as_ref()
                .map(|b| b.width as i64 * b.height as i64)
                .unwrap_or(-1);
            if area > best_area {
                best = Some(info);
            }
        }
    }
    if best.is_none() {
        // Fallback: some CS 1.6 repacks rename the executable, so match by
        // window title/class instead of the process name.
        best = find_window_by_game_title(game);
    }
    best
}

fn list_processes() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let name = wide_array_to_string(&entry.szExeFile);
                out.push((entry.th32ProcessID, name));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

fn wide_array_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

struct EnumCtx {
    pid: u32,
    best_hwnd: HWND,
    best_area: i64,
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut EnumCtx);
    if IsWindowVisible(hwnd) == 0 {
        return TRUE;
    }
    let mut pid: DWORD = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid != ctx.pid {
        return TRUE;
    }
    let mut rc: RECT = std::mem::zeroed();
    if GetClientRect(hwnd, &mut rc) == 0 {
        return TRUE;
    }
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if w < 320 || h < 200 {
        return TRUE;
    }
    let area = w as i64 * h as i64;
    if area > ctx.best_area {
        ctx.best_area = area;
        ctx.best_hwnd = hwnd;
    }
    TRUE
}

fn find_window_for_process(pid: u32, exe: &str) -> Option<WindowInfo> {
    unsafe {
        let mut ctx = EnumCtx {
            pid,
            best_hwnd: ptr::null_mut(),
            best_area: 0,
        };
        EnumWindows(Some(enum_windows_proc), &mut ctx as *mut EnumCtx as LPARAM);
        if ctx.best_hwnd.is_null() {
            return None;
        }
        build_window_info(ctx.best_hwnd, pid, exe)
    }
}

fn build_window_info(hwnd: HWND, pid: u32, exe: &str) -> Option<WindowInfo> {
    unsafe {
        let mut rc: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut rc) == 0 {
            return None;
        }
        let mut pt = POINT { x: 0, y: 0 };
        if ClientToScreen(hwnd, &mut pt) == 0 {
            return None;
        }
        let width = rc.right - rc.left;
        let height = rc.bottom - rc.top;
        if width < 320 || height < 200 {
            return None;
        }
        let mut title_buf = [0u16; 256];
        let n = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        let title = if n > 0 {
            String::from_utf16_lossy(&title_buf[..n as usize])
        } else {
            String::new()
        };
        Some(WindowInfo {
            hwnd: hwnd as isize,
            pid,
            exe: exe.to_string(),
            title,
            x: pt.x,
            y: pt.y,
            width,
            height,
        })
    }
}

struct TitleCtx {
    game: GameKind,
    best_hwnd: HWND,
    best_pid: u32,
    best_area: i64,
}

unsafe fn window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if n > 0 {
        String::from_utf16_lossy(&buf[..n as usize])
    } else {
        String::new()
    }
}

unsafe fn window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if n > 0 {
        String::from_utf16_lossy(&buf[..n as usize])
    } else {
        String::new()
    }
}

fn title_matches_game(game: GameKind, title: &str, class: &str) -> bool {
    let t = title.to_lowercase();
    let c = class.to_lowercase();
    match game {
        GameKind::Cs16 => {
            let cs_title = (t.contains("counter-strike") || t.contains("counter strike"))
                && !t.contains("global offensive")
                && !t.contains("counter-strike 2")
                && !t.contains("counter strike 2");
            let cs_class = c == "valve001"
                && !t.contains("global offensive")
                && !t.contains("counter-strike 2");
            cs_title || cs_class || t.contains("cs 1.6") || t.contains("1.6")
        }
        GameKind::CsGo => {
            t.contains("global offensive") || (c == "valve001" && t.contains("counter"))
        }
        GameKind::Cs2 => {
            t.contains("counter-strike 2")
                || t.contains("counter strike 2")
                || t == "cs2"
                || (c == "valve001" && t.contains("counter-strike") && !t.contains("global"))
        }
    }
}

unsafe extern "system" fn enum_title_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut TitleCtx);
    if IsWindowVisible(hwnd) == 0 {
        return TRUE;
    }
    let mut rc: RECT = std::mem::zeroed();
    if GetClientRect(hwnd, &mut rc) == 0 {
        return TRUE;
    }
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if w < 320 || h < 200 {
        return TRUE;
    }
    let title = window_title(hwnd);
    let class = window_class(hwnd);
    if !title_matches_game(ctx.game, &title, &class) {
        return TRUE;
    }
    let mut pid: DWORD = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    let area = w as i64 * h as i64;
    if area > ctx.best_area {
        ctx.best_area = area;
        ctx.best_hwnd = hwnd;
        ctx.best_pid = pid;
    }
    TRUE
}

fn find_window_by_game_title(game: GameKind) -> Option<WindowInfo> {
    unsafe {
        let mut ctx = TitleCtx {
            game,
            best_hwnd: ptr::null_mut(),
            best_pid: 0,
            best_area: 0,
        };
        EnumWindows(Some(enum_title_proc), &mut ctx as *mut TitleCtx as LPARAM);
        if ctx.best_hwnd.is_null() {
            return None;
        }
        build_window_info(ctx.best_hwnd, ctx.best_pid, "window")
    }
}

/// Captures a rectangle of the desktop (screen coordinates) into RGBA pixels.
pub fn capture_rect(x: i32, y: i32, w: i32, h: i32) -> Option<RgbaImage> {
    if w <= 0 || h <= 0 || w > 16384 || h > 16384 {
        return None;
    }
    unsafe {
        let screen_dc: HDC = GetDC(ptr::null_mut());
        if screen_dc.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_null() {
            ReleaseDC(ptr::null_mut(), screen_dc);
            return None;
        }
        let hbm: HBITMAP = CreateCompatibleBitmap(screen_dc, w, h);
        if hbm.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(ptr::null_mut(), screen_dc);
            return None;
        }
        let old = SelectObject(mem_dc, hbm as HGDIOBJ);
        let mut img = None;
        if BitBlt(mem_dc, 0, 0, w, h, screen_dc, x, y, SRCCOPY) != 0 {
            img = read_bitmap(mem_dc, hbm, w, h);
        }
        SelectObject(mem_dc, old);
        DeleteObject(hbm as HGDIOBJ);
        DeleteDC(mem_dc);
        ReleaseDC(ptr::null_mut(), screen_dc);
        img
    }
}

unsafe fn read_bitmap(hdc: HDC, hbm: HBITMAP, w: i32, h: i32) -> Option<RgbaImage> {
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
    let lines = GetDIBits(
        hdc,
        hbm,
        0,
        h as UINT,
        buf.as_mut_ptr() as *mut _,
        &mut bmi,
        DIB_RGB_COLORS,
    );
    if lines == 0 {
        return None;
    }
    for px in buf.chunks_exact_mut(4) {
        px.swap(0, 2);
        px[3] = 255;
    }
    RgbaImage::from_raw(w as u32, h as u32, buf)
}
