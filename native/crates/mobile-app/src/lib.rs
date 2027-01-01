//! Rust-native Nodescale Code application. The UI is built with egui/eframe.
#![allow(unsafe_code)]

mod app;

pub use app::NodescaleCode;

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    eframe::start_app("Nodescale Code", app, Box::new(|_cc| Ok(Box::new(NodescaleCode::default()))));
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native("Nodescale Code", options, Box::new(|_cc| Ok(Box::new(NodescaleCode::default()))))
}
