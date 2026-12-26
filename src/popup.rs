//! The popup is a real Explorer view of the group folder
use std::{path::Path, sync::{atomic::{AtomicIsize, Ordering}, Mutex}};
use windows::{core::*, Win32::{Foundation::*, Graphics::Gdi::*, System::{LibraryLoader::GetModuleHandleW, Com::*, Ole::OleInitialize, Threading::GetCurrentProcessId},
    UI::{Shell::{*, Common::ITEMIDLIST}, WindowsAndMessaging::*, Input::KeyboardAndMouse::*}}};

static POPUP: AtomicIsize = AtomicIsize::new(0);
static OUTSIDE: Mutex<Option<(i32, i32)>> = Mutex::new(None);

// Close only on a click outside (dragging files in keeps it open)
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let m = w.0 as u32;
        if m == WM_LBUTTONDOWN || m == WM_RBUTTONDOWN {
            let root = GetAncestor(WindowFromPoint(p), GA_ROOT);
            let mut pid = 0;
            GetWindowThreadProcessId(root, Some(&mut pid));
            let mut c = [0u16; 16];
            let n = GetClassNameW(root, &mut c) as usize;
            // Context menus and dialogs do not count as outside
            let class = String::from_utf16_lossy(&c[..n]);
            let inside = pid == GetCurrentProcessId() || class == "#32768" || class == "#32770";
            *OUTSIDE.lock().unwrap() = (!inside).then_some((p.x, p.y));
        } else if m == WM_LBUTTONUP || m == WM_RBUTTONUP {
            if let Some((x, y)) = OUTSIDE.lock().unwrap().take() {
                if (p.x - x).abs() <= 4 && (p.y - y).abs() <= 4 {
                    let h = HWND(POPUP.load(Ordering::Relaxed) as _);
                    let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe extern "system" fn proc_(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}

pub fn run(name: &str, folder: &Path) -> Result<()> {
    unsafe {
        OleInitialize(None)?;
        let class = w!("DeskGroupsPopup");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_), lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        // Do not open the same group twice
        if let Ok(old) = FindWindowW(class, &HSTRING::from(name)) {
            let _ = SetForegroundWindow(old);
            return Ok(());
        }
        let mut p = POINT::default();
        GetCursorPos(&mut p)?;
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let x = (p.x - 210).min(sw - 430).max(0);
        let y = (p.y - 20).min(sh - 380).max(0);
        let h = CreateWindowExW(WS_EX_TOOLWINDOW, class, &HSTRING::from(name),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE | WS_CLIPCHILDREN, x, y, 420, 320, None, None, None, None)?;
        POPUP.store(h.0 as isize, Ordering::Relaxed);
        let module: HINSTANCE = GetModuleHandleW(None)?.into();
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0)?;
        let mut rc = RECT::default();
        GetClientRect(h, &mut rc)?;
        let eb: IExplorerBrowser = CoCreateInstance(&ExplorerBrowser, None, CLSCTX_INPROC_SERVER)?;
        let settings = FOLDERSETTINGS { ViewMode: FVM_ICON.0 as u32, fFlags: FWF_AUTOARRANGE.0 as u32 };
        eb.Initialize(h, &rc, Some(&settings))?;
        let mut pidl: *mut ITEMIDLIST = std::ptr::null_mut();
        SHParseDisplayName(&HSTRING::from(folder.as_os_str()), None::<&IBindCtx>, &mut pidl, 0, None)?;
        eb.BrowseToIDList(pidl, 0)?;
        CoTaskMemFree(Some(pidl as _));
        // Empty input lets this process take focus
        SendInput(&[INPUT::default()], std::mem::size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(h);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let mut cls = [0u16; 16];
            let n = GetClassNameW(msg.hwnd, &mut cls) as usize;
            let editing = String::from_utf16_lossy(&cls[..n]) == "Edit";
            if msg.message == WM_KEYDOWN && !editing {
                let key = msg.wParam.0 as u16;
                if key == VK_ESCAPE.0 { break; }
                let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
                if ctrl || [VK_DELETE.0, VK_F2.0, VK_F5.0, VK_RETURN.0].contains(&key) {
                    if let Ok(view) = eb.GetCurrentView::<IShellView>() {
                        let _ = view.TranslateAccelerator(&msg);
                        continue;
                    }
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        eb.Destroy()?;
    }
    Ok(())
}
