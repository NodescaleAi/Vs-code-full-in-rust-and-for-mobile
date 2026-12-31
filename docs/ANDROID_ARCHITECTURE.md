# Android architecture

## Target

Android phones and tablets are the first-class product target. The application and editor logic should remain Rust. Android-specific integration is isolated behind narrow platform interfaces.

## Required platform adapters

- Application lifecycle and activity integration.
- Keyboard, IME composition, hardware-key events, and back navigation.
- Storage Access Framework (SAF) document picking and persistable URI permissions.
- Scoped storage and workspace access.
- Clipboard, share intents, haptics, and display metrics.
- Terminal/process integration, subject to Android platform restrictions.

## UI backend decision

The UI backend has not yet been selected. Before adding a dependency, evaluate Rust-native Android support, touch input, text shaping, accessibility, rendering performance, maintenance activity, licensing, and APK size. The chosen backend must be documented with a minimal Android build proof.

## Layering

The editor engine must not depend on Android APIs or UI widgets. The UI sends commands and receives immutable state snapshots/events. Platform adapters implement filesystem and lifecycle capabilities.

## Initial device verification

The first Android milestone must produce and install a debug APK, open a workspace through the Android document picker, edit UTF-8 text, save it, and survive background/foreground lifecycle transitions.
