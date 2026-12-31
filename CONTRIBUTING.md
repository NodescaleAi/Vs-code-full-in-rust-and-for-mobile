# Contributing to Nodescale Code

Thanks for helping improve Nodescale Code.

## Start here
1. Read `AGENTS.md` and the relevant architecture documents.
2. Check `docs/FEATURES.md` and `docs/ROADMAP.md` to understand current status.
3. Open an issue or describe the problem before large architectural changes.

## Local checks
```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

For Android-specific changes, follow `docs/ANDROID_ARCHITECTURE.md` and record the target ABI/device used for verification.

## Pull requests
Include:
- Problem and intended behavior.
- Design/architecture impact.
- Tests added and commands run.
- Android device/API level results for platform-specific changes.
- Screenshots for visible UI changes when possible.

Do not include secrets, signing credentials, personal data, or generated build directories.
