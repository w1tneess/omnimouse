#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod hid_win;
mod mouse_art;
mod profile;
mod protocol;
mod theme;
mod win_mouse;

use eframe::egui;

fn build_app_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let ny = (y as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let idx = (y * size + x) * 4;

            // Dark rounded square background
            let corner = nx.abs().max(ny.abs());
            if corner <= 0.94 {
                rgba[idx] = 0x10;
                rgba[idx + 1] = 0x13;
                rgba[idx + 2] = 0x17;
                rgba[idx + 3] = 0xFF;

                // Stylized mouse body silhouette
                let mx = nx / 0.44;
                let my = ny / 0.68;
                let d = mx * mx + my * my;
                if d <= 1.0 {
                    rgba[idx] = 0x1D;
                    rgba[idx + 1] = 0x22;
                    rgba[idx + 2] = 0x29;
                    if d >= 0.78 {
                        rgba[idx] = 0x5D;
                        rgba[idx + 1] = 0xDE;
                        rgba[idx + 2] = 0x89;
                    }
                    // Phosphor wheel LED
                    if nx.abs() < 0.09 && ny > -0.46 && ny < -0.10 {
                        rgba[idx] = 0x5D;
                        rgba[idx + 1] = 0xDE;
                        rgba[idx + 2] = 0x89;
                    }
                    // Center split line
                    if nx.abs() < 0.025 && ny < 0.0 && ny > -0.68 {
                        rgba[idx] = 0x0B;
                        rgba[idx + 1] = 0x0D;
                        rgba[idx + 2] = 0x0F;
                    }
                }
            }
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Sentinel Control — Cosmic Byte Sentinel")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([920.0, 620.0])
            .with_icon(build_app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Sentinel Control",
        options,
        Box::new(|cc| Ok(Box::new(app::SentinelApp::new(cc)))),
    )
}
