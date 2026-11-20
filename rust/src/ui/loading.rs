//! The window while Linewright starts: its mark and a spinner, shown while the system's fonts are found and read
//! on another thread, so the window opens at once instead of staying blank.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

use eframe::egui::{self, Align2, FontId, Rect, vec2};

use super::{app::LinewrightApp, logo, theme};
use crate::fonts;

/// Linewright starting: the loading screen until the fonts are ready, then the main window.
pub struct Startup {
    path: Option<PathBuf>,
    fonts_ready: Receiver<()>,
    app: Option<LinewrightApp>,
}

impl Startup {
    /// Start reading the fonts; `path` is the drawing to open once the window is ready.
    pub fn new(path: Option<PathBuf>) -> Startup {
        let (sender, fonts_ready) = mpsc::channel();
        std::thread::spawn(move || {
            // The catalog and font bytes are cached, so the window's start-up finds them already read.
            let catalog = fonts::catalog();
            for file in catalog.ui_font().into_iter().chain(catalog.mono_font()).chain(catalog.fallbacks()) {
                fonts::load(&file);
            }
            let _ = sender.send(());
        });
        Startup { path, fonts_ready, app: None }
    }
}

impl eframe::App for Startup {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if let Some(app) = self.app.as_mut() {
            return app.update(ctx, frame);
        }
        // A thread that panicked still counts as done: the window then starts with what it can find.
        if !matches!(self.fonts_ready.try_recv(), Err(mpsc::TryRecvError::Empty)) {
            self.app = Some(LinewrightApp::new(ctx, self.path.take()));
            ctx.request_repaint();
            return;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme::PANEL)).show(ctx, |ui| {
            let center = ui.max_rect().center();
            logo::paint(ui.painter(), Rect::from_center_size(center - vec2(0.0, 40.0), vec2(72.0, 72.0)));
            ui.painter().text(center + vec2(0.0, 24.0), Align2::CENTER_CENTER, "Linewright", FontId::proportional(22.0), theme::TEXT);
            let spinner = Rect::from_center_size(center + vec2(0.0, 64.0), vec2(20.0, 20.0));
            ui.put(spinner, egui::Spinner::new().size(20.0).color(theme::ACCENT));
        });
    }
}
