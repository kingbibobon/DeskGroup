#![windows_subsystem = "windows"]
mod win;
mod popup;
mod pos;
mod tray;
mod menu;
mod click;
use eframe::egui;
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::Command};
use windows::{core::w, Win32::{Foundation::*, System::Threading::CreateMutexW}};

fn data() -> PathBuf { dirs::data_dir().unwrap().join("DeskGroups") }
fn folder(name: &str) -> PathBuf { data().join("Group").join(name) }
fn desktop_link(name: &str) -> PathBuf { dirs::desktop_dir().unwrap().join(format!("{name}.lnk")) }
fn list(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n != "desktop.ini")).collect();
    v.sort();
    v
}

/// Draw the group's 2x2 icon and apply it to the desktop shortcut
fn refresh(name: &str) {
    let mut img = image::RgbaImage::from_fn(256, 256, |x, y| {
        let (dx, dy) = ((64 - x.min(255 - x) as i32).max(0), (64 - y.min(255 - y) as i32).max(0));
        image::Rgba([255, 255, 255, if dx * dx + dy * dy <= 64 * 64 { 65 } else { 0 }])
    });
    for (i, p) in list(&folder(name)).iter().take(4).enumerate() {
        if let Some(ic) = win::icon(p) {
            let small = image::imageops::resize(&ic, 96, 96, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(&mut img, &small, 24 + (i as i64 % 2) * 112, 24 + (i as i64 / 2) * 112);
        }
    }
    // New file name each time so Windows skips its icon cache
    let icons = data().join("icons").join(name);
    let _ = fs::remove_dir_all(&icons);
    let _ = fs::create_dir_all(&icons);
    let stamp = std::time::UNIX_EPOCH.elapsed().map(|d| d.as_millis()).unwrap_or(0);
    let ico = icons.join(format!("{stamp}.ico"));
    if img.save(&ico).is_ok() {
        let exe = std::env::current_exe().unwrap();
        let _ = win::shortcut(&desktop_link(name), &exe, &format!("--open \"{name}\""), Some(&ico));
    }
}

fn add(name: &str, files: &[PathBuf]) {
    let dir = folder(name);
    let _ = fs::create_dir_all(&dir);
    for f in files {
        let Some(file) = f.file_name() else { continue };
        let ext = f.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        if ext == "lnk" || ext == "url" {
            let _ = fs::copy(f, dir.join(file));
        } else {
            let mut n = file.to_os_string();
            n.push(".lnk");
            let _ = win::shortcut(&dir.join(n), f, "", None);
        }
    }
    refresh(name);
}

/// Background loop: redraw icons when a group folder changes
fn watch() {
    win::init();
    let mut seen: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    let mut restored = !std::env::args().any(|a| a == "--restore"); // restore positions only at Windows startup
    loop {
        let links: Vec<(String, String)> = list(&data().join("Group")).iter()
            .map(|g| g.file_name().unwrap().to_string_lossy().into_owned())
            .map(|n| { let l = desktop_link(&n).to_string_lossy().into_owned(); (n, l) }).collect();
        if pos::sync(&data().join("positions.txt"), &links, !restored).is_ok() { restored = true; }
        for g in list(&data().join("Group")) {
            let now = list(&g);
            let name = g.file_name().unwrap().to_string_lossy().into_owned();
            if seen.get(&g) != Some(&now) && desktop_link(&name).exists() {
                refresh(&name);
                seen.insert(g, now);
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}
fn set_autostart(on: bool) {
    let flag = data().join("no_autostart");
    let _ = fs::create_dir_all(data());
    let _ = if on { fs::remove_file(flag) } else { fs::write(flag, "") };
    let root = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    if let Ok((key, _)) = root.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
        let exe = std::env::current_exe().unwrap();
        let _ = if on { key.set_value("DeskGroups", &format!("\"{}\" --watch --restore", exe.display())) }
            else { key.delete_value("DeskGroups") };
    }
}

struct App { name: String, confirm: Option<String>, menu: bool, focused: bool }

impl App {
    fn manager_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Desk Groups");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.name);
            let name = self.name.trim().to_string();
            let ok = !name.is_empty() && !name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
                && !name.ends_with('.') && !desktop_link(&name).exists();
            if ui.add_enabled(ok, egui::Button::new("New")).clicked() { add(&name, &[]); self.name.clear(); }
        });
        ui.separator();
        for g in list(&data().join("Group")) {
            let n = g.file_name().unwrap().to_string_lossy().into_owned();
            ui.horizontal(|ui| {
                ui.label(&n);
                if ui.button("Folder").clicked() { let _ = Command::new("explorer").arg(&g).spawn(); }
                if ui.button("Add to desktop").clicked() { refresh(&n); }
                let sure = self.confirm.as_deref() == Some(&n);
                if ui.button(if sure { "Confirm delete?" } else { "Delete" }).clicked() {
                    if sure { let _ = fs::remove_file(desktop_link(&n)); let _ = fs::remove_dir_all(&g); }
                    self.confirm = if sure { None } else { Some(n.clone()) };
                }
            });
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, v: &egui::Visuals) -> [f32; 4] {
        if self.menu { [0.0; 4] } else { v.panel_fill.to_normalized_gamma_f32() }
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.menu { return menu::ui(ctx, &mut self.focused); }
        egui::CentralPanel::default().frame(egui::Frame::central_panel(&ctx.style()).inner_margin(14.0))
            .show(ctx, |ui| self.manager_ui(ui));
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    win::init();
    match args.first().map(String::as_str) {
        Some("--watch") => { tray::run(watch); return Ok(()); }
        Some("--menu") => {}
        Some("--open") if args.len() > 1 => {
            // Restart the app if it was closed (a mutex prevents duplicates)
            let _ = Command::new(std::env::current_exe().unwrap()).arg("--watch").spawn();
            // Files dropped onto a group icon on the desktop
            if args.len() > 2 {
                add(&args[1], &args[2..].iter().map(PathBuf::from).collect::<Vec<_>>());
                return Ok(());
            }
            if let Err(e) = popup::run(&args[1], &folder(&args[1])) { eprintln!("{e}"); }
            return Ok(());
        }
        _ => {
            set_autostart(menu::autostart_on());
            let _ = Command::new(std::env::current_exe().unwrap()).arg("--watch").spawn();
        }
    }
    let is_menu = args.first().is_some_and(|a| a == "--menu");
    let mut view = egui::ViewportBuilder::default().with_inner_size([440.0, 340.0]);
    if is_menu {
        let height = (232.0 + 40.0 * list(&data().join("Group")).len() as f32).min(600.0);
        let mut p = windows::Win32::Foundation::POINT::default();
        let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) };
        view = view.with_inner_size([250.0, height])
            .with_position([(p.x as f32 - 250.0).max(0.0), (p.y as f32 - height - 8.0).max(0.0)])
            .with_decorations(false).with_transparent(true).with_taskbar(false).with_always_on_top();
    }
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/app.png")) {
        view = view.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport: view, ..Default::default() };
    eframe::run_native("Desk Groups", options, Box::new(move |cc| {
        if let Ok(font) = fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            let mut f = egui::FontDefinitions::default();
            f.font_data.insert("vi".into(), egui::FontData::from_owned(font));
            f.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "vi".into());
            cc.egui_ctx.set_fonts(f);
        }
        menu::style(&cc.egui_ctx);
        Ok(Box::new(App { name: String::new(), confirm: None, menu: is_menu, focused: false }))
    }))
}
