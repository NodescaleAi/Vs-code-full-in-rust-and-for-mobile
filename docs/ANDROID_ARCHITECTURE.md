# Android architecture

## Target

Android phones and tablets are the first-class product target. Application logic and editor behavior remain in Rust. Android-specific integration is isolated behind narrow platform interfaces.

## UI backend: Slint

The initial UI shell uses Slint with its Rust API and Android Activity backend. The mobile application is a Rust library built as a `cdylib`; Android enters through the NativeActivity integration. The same UI component is used by the desktop development binary.

- Slint UI source: `native/crates/mobile-app/ui/main.slint`
- Rust entry points: `native/crates/mobile-app/src/lib.rs`
- Build integration: `native/crates/mobile-app/build.rs`
- Cargo workspace: `native/Cargo.toml`

Official platform guide: https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/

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
- NDK r30 or newer for the documented prebuilt Skia renderer path.
- Java only if the selected APK packaging workflow requires it.

The repository CI checks the Rust Android library target. A successful cross-target check is not the same as a packaged, installed, device-tested APK.

## Initial device verification

The first Android milestone must produce and install a debug APK, open a workspace through the Android document picker, edit UTF-8 text, save it, and survive background/foreground lifecycle transitions.
