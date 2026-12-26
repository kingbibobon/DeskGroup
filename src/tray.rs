//! Tray icon that opens the rounded menu
use std::{process::Command, sync::atomic::{AtomicU32, Ordering}};
use windows::{core::*, Win32::{Foundation::*, System::{Threading::CreateMutexW, LibraryLoader::GetModuleHandleW},
    UI::{Shell::*, WindowsAndMessaging::*}}};

static TASKBAR: AtomicU32 = AtomicU32::new(0);
const CALLBACK: u32 = WM_APP + 1;

unsafe fn data(h: HWND) -> NOTIFYICONDATAW {
    let mut d = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP, uCallbackMessage: CALLBACK, ..Default::default() };
    if let Ok(module) = GetModuleHandleW(None) {
        // Icon 1 is embedded into the exe by build.rs
        d.hIcon = LoadIconW(HINSTANCE::from(module), PCWSTR(1 as *const u16)).unwrap_or_default();
    }
    for (to, c) in d.szTip.iter_mut().zip("Desk Groups".encode_utf16()) { *to = c; }
    d
}
unsafe extern "system" fn proc_(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == CALLBACK && (l.0 as u32 == WM_LBUTTONUP || l.0 as u32 == WM_RBUTTONUP) {
        let _ = SetForegroundWindow(h);
        if let Ok(exe) = std::env::current_exe() { let _ = Command::new(exe).arg("--menu").spawn(); }
    } else if m == TASKBAR.load(Ordering::Relaxed) {
        let _ = Shell_NotifyIconW(NIM_ADD, &data(h)); // Explorer restarted
    } else if m == WM_DESTROY {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data(h));
        PostQuitMessage(0);
    } else {
        return DefWindowProcW(h, m, w, l);
    }
    LRESULT(0)
}
pub fn run(background: fn()) {
    unsafe {
        let _mutex = CreateMutexW(None, false, w!("DeskGroupsWatch"));
        if GetLastError() == ERROR_ALREADY_EXISTS { return; }
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = crate::click::start();
        TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        let class = w!("DeskGroupsTray");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_), lpszClassName: class, ..Default::default() });
        let Ok(h) = CreateWindowExW(Default::default(), class, class, WS_POPUP, 0, 0, 0, 0, None, None, None, None) else { return };
        let _ = Shell_NotifyIconW(NIM_ADD, &data(h));
        std::thread::spawn(background);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() { DispatchMessageW(&msg); }
    }
}
pub fn quit() {
    unsafe {
        if let Ok(h) = FindWindowW(w!("DeskGroupsTray"), None) {
            let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}
