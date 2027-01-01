# Android architecture

## Target

Android phones and tablets are first-class targets. Application logic and editor behavior remain in Rust. Android-specific integration is isolated behind narrow platform interfaces.

## UI backend: egui/eframe

The native workbench uses egui for immediate-mode UI and eframe for desktop and Android application integration.

- Rust UI: `native/crates/mobile-app/src/app.rs`
- Android and desktop entry points: `native/crates/mobile-app/src/lib.rs`
- Desktop runner: `native/crates/mobile-app/src/main.rs`
- Cargo workspace: `native/Cargo.toml`

The Android library uses eframe's NativeActivity integration and builds as a `cdylib`. The same Rust workbench is used by the desktop development binary.

## Required platform adapters

- Application lifecycle and activity integration.
- Keyboard, IME composition, hardware-key events, and back navigation.
- Storage Access Framework (SAF) document picking and persistable URI permissions.
- Scoped storage and workspace access.
- Clipboard, share intents, haptics, and display metrics.
- Terminal/process integration, subject to Android platform restrictions.

## Layering

The editor engine must not depend on Android APIs or UI widgets. The UI sends commands and receives state snapshots/events. Platform adapters implement filesystem and lifecycle capabilities.

## Build prerequisites

- Stable Rust toolchain and the `aarch64-linux-android` target.
- Android SDK and NDK configured through `ANDROID_HOME` and `ANDROID_NDK_ROOT`.
- NDK r30 or newer for the current CI target-check environment.
- Java only if the selected APK packaging workflow requires it.

The repository CI checks the Rust Android library target. A successful cross-target check is not the same as a packaged, installed, device-tested APK.

## Initial device verification

The first Android release milestone must produce and install a debug APK, open a workspace through the Android document picker, edit UTF-8 text, save it, and survive background/foreground lifecycle transitions.
