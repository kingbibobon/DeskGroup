//! Soft flat rounded menu
use super::*;
use eframe::egui::{Color32, Stroke, vec2};

pub fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = Color32::from_rgb(246, 247, 251);
    let w = &mut v.widgets;
    for (s, fill) in [(&mut w.inactive, (232, 234, 244)), (&mut w.hovered, (222, 227, 255)), (&mut w.active, (204, 212, 255))] {
        s.weak_bg_fill = Color32::from_rgb(fill.0, fill.1, fill.2);
        s.bg_stroke = Stroke::NONE;
        s.rounding = 10.0.into();
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| { s.spacing.button_padding = vec2(12.0, 8.0); s.spacing.item_spacing = vec2(8.0, 6.0); });
}
pub fn autostart_on() -> bool { !data().join("no_autostart").exists() }

fn run_self(args: &[&str]) {
    if let Ok(exe) = std::env::current_exe() { let _ = Command::new(exe).args(args).spawn(); }
}
pub fn ui(ctx: &egui::Context, focused: &mut bool) {
    let frame = egui::Frame::none().fill(Color32::from_rgb(250, 250, 253)).rounding(16.0).inner_margin(12.0);
    let mut close = false;
    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        egui::ScrollArea::vertical().show(ui, |ui| ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            ui.label(egui::RichText::new("Desk Groups").strong().size(16.0));
            if ui.button("➕  New group / Manage").clicked() { run_self(&[]); close = true; }
            for g in list(&data().join("Group")) {
                let n = g.file_name().unwrap().to_string_lossy().into_owned();
                if ui.button(format!("🗀  {n}")).clicked() { run_self(&["--open", &n]); close = true; }
            }
            ui.separator();
            if ui.button("🗁  Open Group folder").clicked() {
                let _ = Command::new("explorer").arg(data().join("Group")).spawn();
                close = true;
            }
            let on = autostart_on();
            if ui.button(if on { "✔  Start with Windows" } else { "     Start with Windows" }).clicked() {
                set_autostart(!on);
            }
            if ui.button("✖  Exit").clicked() { tray::quit(); close = true; }
        }));
    });
    let focus = ctx.input(|i| i.viewport().focused) == Some(true);
    *focused |= focus;
    if close || (*focused && !focus) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}
