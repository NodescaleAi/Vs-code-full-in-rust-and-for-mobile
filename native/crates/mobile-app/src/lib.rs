//! Rust-native Nodescale Code application. The UI is built with egui/eframe.

mod app;

pub use app::NodescaleCode;

/// Starts the application through Android's Rust NativeActivity entry point.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    eframe::run_native(
        "Nodescale Code",
        options,
        Box::new(|_cc| Ok(Box::new(NodescaleCode::default()))),
    )
    .expect("Nodescale Code Android event loop failed");
}

/// Starts the desktop application.
#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result {
    eframe::run_native(
        "Nodescale Code",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(NodescaleCode::default()))),
    )
}
