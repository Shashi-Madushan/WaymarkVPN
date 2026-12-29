# macOS native design: code summary

## What changed
- `src/app.css`: new design tokens (system accent, light and dark, Windows overrides, reduced transparency) and shared controls.
- `src/routes/+page.svelte`, `Sidebar`: floating dotted sidebar, sticky toolbar with title and actions. The footer moved to Settings.
- `src/routes/tray/+page.svelte`: popover in the style of Control Center.
- All pages, dialogs and pop-up menus in `src/lib/components/` use the shared controls.
- `src-tauri/src/app_menu.rs` (macOS only): Settings (Cmd+comma) in the app menu and the pages in View (Cmd+1 to Cmd+9 for the first nine). It sends `navigate` to the main window.
- `src-tauri/tauri.conf.json`: window buttons moved to sit inside the sidebar.
- `scripts/screenshots/capture.mjs`: finds the former tabs as radio buttons.

## Build and test (2026-12-29)
| Check | Result |
|---|---|
| `npm run check` | 0 errors, 0 warnings |
| `npm run build` | passes |
| `npm run test:scripts` | 54 passed |
| `cargo test` | 544 passed, 2 ignored |
| `cargo clippy --all-targets` | no warnings |
| Screens with demo data in Chromium: light, dark, 520 px wide, Windows layout | reviewed, no sideways scrolling in the final captures |

## Not checked
- The built app was not opened, because the live VPN runs on this Mac. Still to look at: the View and Settings menu items, the position of the window buttons, and the window material behind the sidebar.
- The Windows layout was only simulated on a Mac.
- The images in `docs/images` and `docs-site/assets/images` still show the old design (`npm run screenshots` replaces them).
