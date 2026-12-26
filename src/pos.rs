//! Save and restore desktop group icon positions (positions.txt)
use std::{collections::HashMap, fs, path::Path};
use windows::{core::*, Win32::{Foundation::POINT, System::Com::*, UI::Shell::{*, Common::{ITEMIDLIST, STRRET}}}};

/// links: (group name, shortcut path)
pub fn sync(config: &Path, links: &[(String, String)], restore: bool) -> Result<()> {
    let mut saved: HashMap<String, (i32, i32)> = fs::read_to_string(config).unwrap_or_default().lines()
        .filter_map(|l| { let mut p = l.split('\t'); Some((p.next()?.into(), (p.next()?.parse().ok()?, p.next()?.parse().ok()?))) })
        .collect();
    let old = saved.clone();
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let empty = VARIANT::default();
        let mut hwnd = 0;
        let desktop = windows.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let view: IFolderView = browser.QueryActiveShellView()?.cast()?;
        let folder: IShellFolder = view.GetFolder()?;
        for i in 0..view.ItemCount(SVGIO_ALLVIEW)? {
            let pidl: *mut ITEMIDLIST = view.Item(i)?;
            let mut ret = STRRET::default();
            let mut text = PWSTR::null();
            if folder.GetDisplayNameOf(pidl, SHGDN_FORPARSING, &mut ret).is_ok()
                && StrRetToStrW(&mut ret, Some(pidl), &mut text).is_ok() {
                let path = text.to_string().unwrap_or_default().to_lowercase();
                CoTaskMemFree(Some(text.0 as _));
                if let Some((name, _)) = links.iter().find(|l| l.1.to_lowercase() == path) {
                    match saved.get(name) {
                        Some(&(x, y)) if restore => {
                            let item = pidl as *const ITEMIDLIST;
                            let _ = view.SelectAndPositionItems(1, &item, Some(&POINT { x, y }), SVSI_POSITIONITEM.0 as u32);
                        }
                        _ => { if let Ok(p) = view.GetItemPosition(pidl) { saved.insert(name.clone(), (p.x, p.y)); } }
                    }
                }
            }
            CoTaskMemFree(Some(pidl as _));
        }
    }
    if saved != old {
        let text: String = saved.iter().map(|(n, (x, y))| format!("{n}\t{x}\t{y}\n")).collect();
        let _ = fs::write(config, text);
    }
    Ok(())
}
