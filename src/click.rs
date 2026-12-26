//! Single click on a desktop group icon opens its popup (runs in the tray process)
use std::{process::Command, sync::{mpsc, Mutex, OnceLock}};
use windows::{core::*, Win32::{Foundation::*, System::{Com::*, LibraryLoader::GetModuleHandleW},
    UI::{Accessibility::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};

static CLICKS: OnceLock<mpsc::Sender<POINT>> = OnceLock::new();
static DOWN: Mutex<(i32, i32)> = Mutex::new((0, 0));

// The hook must return quickly, so heavy work runs on another thread
unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        let p = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
        if w.0 as u32 == WM_LBUTTONDOWN {
            *DOWN.lock().unwrap() = (p.x, p.y);
        } else if w.0 as u32 == WM_LBUTTONUP {
            let d = *DOWN.lock().unwrap();
            // Dragging an icon is not a click
            if (p.x - d.0).abs() <= 4 && (p.y - d.1).abs() <= 4 {
                if let Some(tx) = CLICKS.get() { let _ = tx.send(p); }
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}
unsafe fn class_of(h: HWND) -> String {
    let mut c = [0u16; 64];
    let n = GetClassNameW(h, &mut c) as usize;
    String::from_utf16_lossy(&c[..n])
}
unsafe fn group_at(ui: &IUIAutomation, p: POINT) -> Option<String> {
    let w = WindowFromPoint(p);
    if class_of(w) != "SysListView32" || class_of(GetParent(w).ok()?) != "SHELLDLL_DefView" { return None; }
    // Ctrl/Shift means selecting, so do not open
    if GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 || GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 { return None; }
    let item = ui.ElementFromPoint(p).ok()?;
    if item.CurrentControlType().ok()? != UIA_ListItemControlTypeId { return None; }
    let name = item.CurrentName().ok()?.to_string();
    (crate::folder(&name).is_dir() && crate::desktop_link(&name).exists()).then_some(name)
}
/// Call from a thread that has a message loop
pub fn start() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let _ = CLICKS.set(tx);
    std::thread::spawn(move || unsafe {
        crate::win::init();
        let Ok(ui) = CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER) else { return };
        for p in rx {
            if let (Some(name), Ok(exe)) = (group_at(&ui, p), std::env::current_exe()) {
                let _ = Command::new(exe).args(["--open", &name]).spawn();
            }
        }
    });
    unsafe {
        let module: HINSTANCE = GetModuleHandleW(None)?.into();
        SetWindowsHookExW(WH_MOUSE_LL, Some(hook), module, 0)?;
    }
    Ok(())
}
