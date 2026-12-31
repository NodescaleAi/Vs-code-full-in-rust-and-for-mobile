//! Rust application shell shared by Android and desktop development builds.

#![allow(unsafe_code)] // Android's NativeActivity entry point requires an exported symbol.

slint::include_modules!();

/// Starts the application after Android initializes its NativeActivity.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("failed to initialize Slint Android backend");
    let window = MainWindow::new().expect("failed to create main window");
    window.run().expect("mobile IDE event loop failed");
}

/// Starts the application on desktop for UI development and smoke testing.
#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    window.run()
}
