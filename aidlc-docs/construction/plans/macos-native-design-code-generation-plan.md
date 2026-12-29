# Code generation plan: macOS native design

Single source of truth for this unit. Requirements in brackets. No stories, no database, no API layer.

- [x] Step 1: Tokens and shared classes in `src/app.css`: colors, accent, type sizes, radii, materials, buttons, inputs, switches, groups [FR2, FR3, NFR1, NFR2, NFR5]
- [x] Step 2: Shared controls: `Select`, `Segmented`, `Dialog`, `ConfirmDialog`, `Icon`, `ThemeToggle` [FR3, FR6, FR7]
- [x] Step 3: Shell: `+page.svelte`, `Sidebar.svelte` [FR1, FR9]
- [x] Step 4: `SettingsView.svelte`, with appearance and brand line [FR5]
- [x] Step 5: Pages: Home, Servers, Data usage, Routing, App controls, Connections, Diagnostics, Engine, Logs, What's new, Ad blocker, Network [FR4]
- [x] Step 6: Dialogs and the downloads menu: import, server editor, QR, cap editor, app picker, feedback, crash log, engine install, welcome tour [FR6, FR7]
- [x] Step 7: Menu bar popover `routes/tray/+page.svelte` [FR7]
- [x] Step 8: App menu in Rust with View and Settings, handled in `+page.svelte`, with a unit test [FR8]
- [x] Step 9: Look at every page in light, dark, narrow and Windows modes, and fix what is wrong [NFR1, NFR3, FR9]
- [x] Step 10: Code summary in `aidlc-docs/construction/macos-native-design/code/summary.md`
