#![cfg_attr(
    all(
        target_os = "windows",
        not(debug_assertions)
    ),
    windows_subsystem = "windows"
)]
mod ui;
mod app;
mod comm;
mod thread;

use crate::app::BlCfg;

use std::error::Error;

use eframe::NativeOptions;
use eframe::egui::ViewportBuilder;


type BResult<T> = Result<T, Box<dyn Error>>;

fn main() -> eframe::Result {
    let opt = NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([370.0, 210.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Configurador Bluetooth",
        opt,
        Box::new(|_cc| Ok(Box::<BlCfg>::default()))
    )
}
