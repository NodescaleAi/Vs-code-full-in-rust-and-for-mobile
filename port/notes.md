# Port notes

## Architecture adaptation

RSCode demonstrates a native Rust workbench with a dedicated Rust workspace under `native/`, separate port tracking, documentation and extension areas. Nodescale Code adopts that repository organization, but its UI and platform layer are Android-first.

## Mobile-specific constraints

- Android scoped storage means workspace access must be based on user-granted document/tree URIs.
- Phone layouts must prioritize the editor and move secondary panes into drawers or collapsible panels.
- Tablets can use persistent sidebars and resizable panes.
- Desktop-only assumptions such as unrestricted shell access, global filesystem paths, and always-present pointer input must not leak into core crates.

## Licensing

Study upstream behavior and preserve notices for any code actually adapted. Do not copy source files, branding, icons, or bundled assets without confirming the applicable license and attribution requirements.
