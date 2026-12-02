#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod app;
mod arabic;
mod chrome;
mod config;
mod doc;
mod editor;
mod explorer;
mod fx;
mod highlight;
mod insights;
mod palette;
mod platform;
mod search;
mod scm;
mod terminal;
mod theme;
mod toolchains;
mod widgets;

use std::time::Instant;

use crate::app::App;

fn main() -> eframe::Result<()> {
    let boot = Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let settings = config::Settings::load();

    let icon = icon_data();
    let native_frame = settings.native_frame;
    let fullscreen = settings.fullscreen;
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([1520.0, 930.0])
        .with_min_inner_size([980.0, 640.0])
        .with_decorations(native_frame)
        .with_fullscreen(fullscreen)
        .with_title("ARther")
        .with_resizable(true)
        .with_icon(icon);

    let options = eframe::NativeOptions {
        viewport,
        multisampling: 4,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "ARther",
        options,
        Box::new(move |cc| {

            crate::theme::install_fonts(&cc.egui_ctx);

            let monitor = cc.egui_ctx.input(|i| i.viewport().monitor_size);
            if let (Some(monitor), false) = (monitor, fullscreen) {
                let width = (monitor.x - 48.0).clamp(640.0, 1520.0);
                let height = (monitor.y - 96.0).clamp(480.0, 930.0);
                let size = egui::Vec2::new(width, height);
                let pos = egui::Pos2::new(
                    ((monitor.x - width) * 0.5).max(0.0),
                    ((monitor.y - height) * 0.5).max(0.0),
                );
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
            }

            let app = App::new(cc, settings, args);
            let elapsed = boot.elapsed();
            eprintln!("[arther] cold start {:.1} ms", elapsed.as_secs_f32() * 1000.0);
            Ok(Box::new(app))
        }),
    )
}

fn icon_data() -> egui::IconData {
    const DIM: u32 = 128;
    egui::IconData {
        rgba: include_bytes!("../assets/icon/arther-128.rgba").to_vec(),
        width: DIM,
        height: DIM,
    }
}
