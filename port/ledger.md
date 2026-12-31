# Feature porting ledger

Status: **planned** means no working implementation yet; **partial** means only a foundation exists; **implemented** requires tests; **device-verified** requires Android device evidence.

| Workbench area | Planned Rust destination | Status |
| --- | --- | --- |
| Application shell / workbench | `native/crates/mobile-app`, future `native/crates/app` | Partial |
| Editor model and transactions | `native/crates/editor-engine` | Partial |
| Editor rendering and input | `native/crates/mobile-app` | Planned |
| Explorer and workspace | `native/crates/workspace` | Partial |
| Search and replace | future workspace search service | Planned |
| Language services / LSP | `native/crates/language-service` | Partial |
| Source control | future source-control crate | Planned |
| Terminal and tasks | future platform process service | Planned |
| Debug adapter | future debug service | Planned |
| Extension host and API | future extension-host crate | Planned |
| Settings, themes and keybindings | future settings service | Planned |
| Android SAF and lifecycle | Android platform adapter | Planned |

## Verification rule

Never mark a row implemented because a screen or button exists. Require a real command/service path, automated tests, and platform verification where applicable.
