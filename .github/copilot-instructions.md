# GitHub Copilot Instructions

Read `AGENTS.md` before making repository changes. For UI work, also read `docs/UI_DESIGN.md`; for Android work, read `docs/ANDROID_ARCHITECTURE.md`.

Keep the application Rust-first and Android-first. Core editor/workspace logic must not depend on Slint or Android. Do not add visual-only controls and describe them as working features. Follow the feature status definitions in `docs/FEATURES.md`. Run formatting, tests, Clippy, and relevant platform checks; report results truthfully.
