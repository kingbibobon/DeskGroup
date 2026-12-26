use std::path::Path;
use windows::{core::*, Win32::{Foundation::*, Graphics::Gdi::*, System::Com::*,
    UI::Shell::*}};

pub const SIZE_PX: u32 = 128;

fn h(p: &Path) -> HSTRING { HSTRING::from(p.as_os_str()) }
pub fn init() { unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } }

pub fn shortcut(lnk: &Path, target: &Path, args: &str, icon: Option<&Path>) -> Result<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&h(target))?;
        l.SetArguments(&HSTRING::from(args))?;
        if let Some(i) = icon { l.SetIconLocation(&h(i), 0)?; }
        l.cast::<IPersistFile>()?.Save(&h(lnk), true)?;
        let wide: Vec<u16> = lnk.to_string_lossy().encode_utf16().chain([0]).collect();
        SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(wide.as_ptr() as _), None);
    }
    Ok(())
}

/// Sharp 128px RGBA icon
pub fn icon(path: &Path) -> Option<image::RgbaImage> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&h(path), None::<&IBindCtx>).ok()?;
        let n = SIZE_PX as i32;
        let bmp = f.GetImage(SIZE { cx: n, cy: n }, SIIGBF_ICONONLY).ok()?;
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut px = vec![0u8; (n * n * 4) as usize];
        let dc = GetDC(None);
        GetDIBits(dc, bmp, 0, n as u32, Some(px.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp);
        for p in px.chunks_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u32;
            if a > 0 { for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } }
        }
        image::RgbaImage::from_raw(SIZE_PX, SIZE_PX, px)
    }
}

