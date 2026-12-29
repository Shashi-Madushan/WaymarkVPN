//! The macOS menu bar menus. Starts from Tauri's default menu, adds Settings to the app menu and lists the
//! pages in View. Choosing one opens the main window and tells it which page to show.

use tauri::menu::{Menu, MenuEvent, MenuItem, MenuItemKind, PredefinedMenuItem};
use tauri::{AppHandle, Emitter};

use crate::tray;

const PREFIX: &str = "page:";
/// Carries the page id. Handled in `src/routes/+page.svelte`.
const NAVIGATE: &str = "navigate";

/// The pages in View, in the order of `pageOrder` in `src/lib/pages.ts`, which also decides their numbers.
/// Settings is not listed: it has its usual place in the app menu.
const PAGES: [(&str, &str); 11] = [
    ("home", "Home"),
    ("profiles", "Servers"),
    ("usage", "Data Usage"),
    ("routing", "Routing"),
    ("diagnostics", "Diagnostics"),
    ("apps", "App Controls"),
    ("connections", "Connections"),
    ("core", "Engine"),
    ("logs", "Logs"),
    ("adblock", "Ad Blocker"),
    ("network", "Network"),
];

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::default(app)?;
    for (index, item) in menu.items()?.iter().enumerate() {
        let MenuItemKind::Submenu(submenu) = item else { continue };
        if index == 0 {
            // After "About" and its separator.
            let settings = MenuItem::with_id(app, format!("{PREFIX}settings"), "Settings…", true, Some("CmdOrCtrl+,"))?;
            submenu.insert_items(&[&settings, &PredefinedMenuItem::separator(app)?], 2)?;
        } else if submenu.text()? == "View" {
            submenu.prepend(&PredefinedMenuItem::separator(app)?)?;
            for (index, (page, label)) in PAGES.iter().enumerate().rev() {
                submenu.prepend(&MenuItem::with_id(app, format!("{PREFIX}{page}"), label, true, shortcut(index))?)?;
            }
        }
    }
    app.set_menu(menu)?;
    app.on_menu_event(open_page);
    Ok(())
}

/// The first nine pages open with Cmd+1 to Cmd+9.
fn shortcut(index: usize) -> Option<String> {
    (index < 9).then(|| format!("CmdOrCtrl+{}", index + 1))
}

fn open_page(app: &AppHandle, event: MenuEvent) {
    let Some(page) = event.id().as_ref().strip_prefix(PREFIX) else { return };
    tray::show_main_window(app);
    let _ = app.emit_to("main", NAVIGATE, page);
}

#[cfg(test)]
#[path = "tests/app_menu.rs"]
mod tests;
