#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Pos2, RichText, Stroke, TextStyle, vec2};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

struct Txt {
    title: &'static str,
    hours: &'static str,
    minutes: &'static str,
    start: &'static str,
    cancel: &'static str,
    shutdown_in: &'static str,
    failed: &'static str,
    warning: &'static str,
}

const EN: Txt = Txt {
    title: "Shutdown Timer",
    hours: "hours",
    minutes: "minutes",
    start: "Start timer",
    cancel: "Cancel",
    shutdown_in: "PC will shut down in",
    failed: "Shutdown failed",
    warning: "Forced shutdown: unsaved work will be lost.\nClosing this window cancels the timer.",
};

const IT: Txt = Txt {
    title: "Timer Spegnimento",
    hours: "ore",
    minutes: "minuti",
    start: "Avvia timer",
    cancel: "Annulla",
    shutdown_in: "Il PC si spegnerà tra",
    failed: "Spegnimento non riuscito",
    warning: "Spegnimento forzato: il lavoro non salvato andrà perso.\nChiudere questa finestra annulla il timer.",
};

fn pick_lang(locale: Option<&str>) -> &'static Txt {
    match locale {
        Some(l) if l.to_ascii_lowercase().starts_with("it") => &IT,
        _ => &EN,
    }
}

fn fmt_hms(secs: u64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// Waits until `end` (true) or until the sender is dropped (false).
/// Polls in short slices against `Instant` so time spent in sleep/hibernation
/// counts, matching the countdown shown in the UI.
fn wait_until(end: Instant, cancel: &Receiver<()>) -> bool {
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        if !matches!(cancel.recv_timeout(left.min(Duration::from_secs(1))), Err(RecvTimeoutError::Timeout)) {
            return false;
        }
    }
}

fn shutdown_now() -> Result<(), String> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // Absolute path: never resolve `shutdown` through the search path.
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let status = Command::new(format!(r"{root}\System32\shutdown.exe"))
        .args(["/s", "/f", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(status.to_string()) }
}

/// Windows 11 22H2+ acrylic backdrop behind the (transparent) window. Returns false if unsupported.
fn apply_backdrop(cc: &eframe::CreationContext) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const u32, size: u32) -> i32;
    }
    let Ok(handle) = cc.window_handle() else { return false };
    let RawWindowHandle::Win32(h) = handle.as_raw() else { return false };
    let set = |attr: u32, val: u32| unsafe { DwmSetWindowAttribute(h.hwnd.get(), attr, &val, 4) } >= 0;
    set(20, 1); // DWMWA_USE_IMMERSIVE_DARK_MODE: dark title bar + dark acrylic tint
    set(38, 3) // DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW (acrylic)
}

const ACCENT: Color32 = Color32::from_rgb(96, 165, 250);
const ACCENT_TEXT: Color32 = Color32::from_rgb(10, 20, 35);
const DANGER: Color32 = Color32::from_rgb(248, 113, 113);
const MUTED: Color32 = Color32::from_gray(150);
const HAND: egui::CursorIcon = egui::CursorIcon::PointingHand;
const BG: Color32 = Color32::from_rgb(28, 28, 32);
const MAX_MINS: u64 = 99 * 60 + 59;

fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semi".into()))
}

/// Segoe UI from the system (falls back to egui's bundled fonts if missing).
fn load_fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    let dir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()) + r"\Fonts\";
    let fallback = defs.families[&FontFamily::Proportional].clone();
    for (name, file, family) in [("segoe", "segoeui.ttf", FontFamily::Proportional), ("segoe-sb", "seguisb.ttf", FontFamily::Name("semi".into()))] {
        let mut chain = fallback.clone();
        if let Ok(bytes) = std::fs::read(dir.clone() + file) {
            defs.font_data.insert(name.into(), Arc::new(egui::FontData::from_owned(bytes)));
            chain.insert(0, name.into());
        }
        defs.families.insert(family, chain);
    }
    ctx.set_fonts(defs);
}

struct Timer {
    end: Instant,
    total: Duration,
    _cancel: Sender<()>, // dropping it cancels the worker
    failed: Receiver<String>,
}

struct App {
    t: &'static Txt,
    glass: bool,
    hours: u64,
    minutes: u64,
    running: Option<Timer>,
    error: Option<String>,
}

impl App {
    fn total_mins(&self) -> u64 {
        self.hours * 60 + self.minutes
    }

    fn set_mins(&mut self, m: u64) {
        let m = m.min(MAX_MINS);
        (self.hours, self.minutes) = (m / 60, m % 60);
    }

    fn start(&mut self) {
        let total = Duration::from_secs(self.total_mins() * 60);
        let end = Instant::now() + total;
        let (cancel_tx, cancel_rx) = mpsc::channel();
        let (err_tx, err_rx) = mpsc::channel();
        thread::spawn(move || {
            if wait_until(end, &cancel_rx)
                && let Err(e) = shutdown_now()
            {
                let _ = err_tx.send(e);
            }
        });
        self.error = None;
        self.running = Some(Timer { end, total, _cancel: cancel_tx, failed: err_rx });
    }
}

fn primary_button(text: &str, fill: Color32, fg: Color32) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_owned()).font(semi(16.0)).color(fg))
        .fill(fill)
        .stroke(Stroke::NONE)
        .min_size(vec2(0.0, 44.0))
        .corner_radius(CornerRadius::same(10))
}

/// Flat chevron stepper button (painted, so it doesn't depend on glyph coverage).
fn chevron(ui: &mut egui::Ui, up: bool, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(64.0, 26.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(HAND);
    if resp.hovered() && enabled {
        ui.painter().rect_filled(rect, 6, Color32::from_white_alpha(14));
    }
    let color = if !enabled {
        Color32::from_gray(70)
    } else if resp.hovered() {
        Color32::WHITE
    } else {
        MUTED
    };
    let (c, d) = (rect.center(), if up { -3.0 } else { 3.0 });
    let pts = vec![c + vec2(-6.0, -d), c + vec2(0.0, d), c + vec2(6.0, -d)];
    ui.painter().add(egui::Shape::line(pts, Stroke::new(2.0, color)));
    enabled && resp.clicked()
}

/// Countdown ring: faint track plus an accent arc for the remaining fraction.
fn ring(p: &egui::Painter, c: Pos2, r: f32, frac: f32) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    p.circle_stroke(c, r, Stroke::new(8.0, Color32::from_white_alpha(16)));
    let n = (96.0 * frac).ceil().max(2.0) as usize;
    let pts = (0..=n)
        .map(|i| {
            let a = -FRAC_PI_2 + TAU * frac * i as f32 / n as f32;
            c + r * vec2(a.cos(), a.sin())
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(8.0, ACCENT)));
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        if self.glass { [0.0; 4] } else { egui::Rgba::from(BG).to_array() }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t = self.t;
        if let Some(e) = self.running.as_ref().and_then(|r| r.failed.try_recv().ok()) {
            self.running = None;
            self.error = Some(format!("{}: {e}", t.failed));
        }
        // Dark tint over the acrylic keeps text readable on bright wallpapers.
        let fill = if self.glass { Color32::from_black_alpha(150) } else { BG };
        let frame = egui::Frame::new().fill(fill).inner_margin(Margin::symmetric(24, 20));
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.vertical_centered_justified(|ui| {
                if let Some(r) = &self.running {
                    let left = r.end.saturating_duration_since(Instant::now());
                    let secs = left.as_millis().div_ceil(1000) as u64;
                    let frac = left.as_secs_f32() / r.total.as_secs_f32();
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 220.0), egui::Sense::hover());
                    let c = rect.center();
                    ring(ui.painter(), c, 100.0, frac);
                    let p = ui.painter();
                    p.text(c - vec2(0.0, 26.0), egui::Align2::CENTER_CENTER, t.shutdown_in, FontId::proportional(13.0), MUTED);
                    p.text(c + vec2(0.0, 8.0), egui::Align2::CENTER_CENTER, fmt_hms(secs), semi(38.0), Color32::WHITE);
                    ui.add_space(18.0);
                    let cancel = primary_button(t.cancel, Color32::from_white_alpha(16), DANGER).stroke(Stroke::new(1.0, Color32::from_white_alpha(24)));
                    if ui.add(cancel).on_hover_cursor(HAND).clicked() {
                        self.running = None;
                    }
                    ui.ctx().request_repaint_after(Duration::from_millis(200));
                } else {
                    // HH : MM with chevron steppers; the scroll wheel over a number also steps it.
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.add_space((ui.available_width() - (2.0 * 96.0 + 24.0 + 8.0)) / 2.0);
                        let total = self.total_mins();
                        for (i, (label, step)) in [(t.hours, 60), (t.minutes, 5)].into_iter().enumerate() {
                            if i == 1 {
                                let colon = egui::Label::new(RichText::new(":").font(semi(44.0)).color(MUTED));
                                ui.add_sized(vec2(24.0, 120.0), colon);
                            }
                            let mut delta: i64 = 0;
                            ui.vertical(|ui| {
                                ui.set_width(96.0);
                                ui.vertical_centered(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if chevron(ui, true, total + step <= MAX_MINS) {
                                        delta = step as i64;
                                    }
                                    let (val, max) = if i == 0 { (&mut self.hours, 99) } else { (&mut self.minutes, 59) };
                                    let dv = egui::DragValue::new(val).range(0..=max).speed(0.15).custom_formatter(|n, _| format!("{n:02}"));
                                    let resp = ui.add_sized(vec2(96.0, 64.0), dv).on_hover_cursor(egui::CursorIcon::ResizeVertical);
                                    if resp.hovered() {
                                        let s: f32 = ui.input(|i| {
                                            i.raw.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum()
                                        });
                                        if s != 0.0 {
                                            delta = s.signum() as i64 * step as i64;
                                        }
                                    }
                                    if chevron(ui, false, total >= step) {
                                        delta = -(step as i64);
                                    }
                                    ui.label(RichText::new(label).size(12.0).color(MUTED));
                                });
                            });
                            if delta != 0 {
                                self.set_mins(total.saturating_add_signed(delta));
                            }
                        }
                    });
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        let presets = [("15m", 15), ("30m", 30), ("1h", 60), ("2h", 120), ("4h", 240)];
                        let gap = 6.0;
                        ui.spacing_mut().item_spacing.x = gap;
                        let w = (ui.available_width() - gap * (presets.len() - 1) as f32) / presets.len() as f32;
                        for (label, mins) in presets {
                            let on = self.total_mins() == mins;
                            let (fill, fg) = if on { (ACCENT, ACCENT_TEXT) } else { (Color32::from_white_alpha(12), Color32::from_gray(210)) };
                            let b = egui::Button::new(RichText::new(label).size(13.0).color(fg))
                                .fill(fill)
                                .stroke(Stroke::new(1.0, if on { ACCENT } else { Color32::from_white_alpha(20) }))
                                .min_size(vec2(w, 30.0))
                                .corner_radius(CornerRadius::same(15));
                            if ui.add(b).on_hover_cursor(HAND).clicked() {
                                self.set_mins(mins);
                            }
                        }
                    });
                    ui.add_space(16.0);
                    let enabled = self.total_mins() > 0;
                    let start = ui.add_enabled(enabled, primary_button(t.start, ACCENT, ACCENT_TEXT));
                    if enabled && start.on_hover_cursor(HAND).clicked() {
                        self.start();
                    }
                }
            });
            ui.add_space(14.0);
            ui.vertical_centered(|ui| {
                if let Some(e) = &self.error {
                    ui.label(RichText::new(e).size(13.0).color(DANGER));
                }
                ui.label(RichText::new(t.warning).size(11.5).color(Color32::from_gray(120)));
            });
        });
    }
}

fn main() -> eframe::Result {
    let t = pick_lang(sys_locale::get_locale().as_deref());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(t.title)
            .with_inner_size([380.0, 370.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_transparent(true)
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("valid icon")),
        ..Default::default()
    };
    eframe::run_native(
        t.title,
        options,
        Box::new(move |cc| {
            let glass = apply_backdrop(cc);
            let ctx = &cc.egui_ctx;
            load_fonts(ctx);
            ctx.set_visuals(egui::Visuals::dark());
            ctx.all_styles_mut(|s| {
                s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
                // Same font for display and edit mode of the hours/minutes DragValues.
                s.text_styles.insert(TextStyle::Name("big".into()), semi(48.0));
                s.drag_value_text_style = TextStyle::Name("big".into());
                s.visuals.panel_fill = Color32::TRANSPARENT;
                s.visuals.window_fill = BG;
                s.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.5);
                s.visuals.text_cursor.stroke.color = ACCENT;
                let w = &mut s.visuals.widgets;
                for (st, a) in [(&mut w.inactive, 0), (&mut w.hovered, 12), (&mut w.active, 20)] {
                    st.bg_fill = Color32::from_white_alpha(a);
                    st.weak_bg_fill = Color32::from_white_alpha(a);
                    st.bg_stroke = Stroke::NONE;
                    st.corner_radius = CornerRadius::same(10);
                    st.expansion = 0.0;
                }
                w.inactive.fg_stroke.color = Color32::WHITE;
                w.hovered.fg_stroke.color = Color32::WHITE;
            });
            Ok(Box::new(App { t, glass, hours: 0, minutes: 30, running: None, error: None }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_and_format() {
        assert_eq!(pick_lang(Some("it-IT")).start, IT.start);
        assert_eq!(pick_lang(Some("it-CH")).start, IT.start);
        assert_eq!(pick_lang(Some("en-US")).start, EN.start);
        assert_eq!(pick_lang(Some("de-DE")).start, EN.start);
        assert_eq!(pick_lang(None).start, EN.start);
        assert_eq!(fmt_hms(0), "00:00:00");
        assert_eq!(fmt_hms(3661), "01:01:01");
        assert_eq!(fmt_hms(99 * 3600 + 59 * 60), "99:59:00");
    }

    #[test]
    fn wait_until_deadline_or_cancel() {
        let (tx, rx) = mpsc::channel();
        assert!(wait_until(Instant::now(), &rx));
        assert!(wait_until(Instant::now() + Duration::from_millis(30), &rx));
        drop(tx);
        assert!(!wait_until(Instant::now() + Duration::from_secs(60), &rx));
    }
}
