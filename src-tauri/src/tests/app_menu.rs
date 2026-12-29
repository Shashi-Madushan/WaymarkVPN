use super::*;

/// The ids inside `pageOrder: Page[] = [...]`.
fn page_order() -> Vec<&'static str> {
    let source = include_str!("../../../src/lib/pages.ts");
    let list = source.split_once("pageOrder: Page[] = [").expect("pageOrder is in pages.ts").1;
    list.split_once(']').unwrap().0.split(',').map(|id| id.trim().trim_matches('\'')).collect()
}

#[test]
fn view_lists_every_page_but_settings_in_the_shortcut_order() {
    let expected: Vec<_> = page_order().into_iter().filter(|id| *id != "settings").collect();
    let listed: Vec<_> = PAGES.iter().map(|(id, _)| *id).collect();
    assert_eq!(listed, expected);
}

#[test]
fn numbered_shortcuts_match_the_window() {
    let order = page_order();
    for (index, (id, _)) in PAGES.iter().enumerate().take(9) {
        assert_eq!(order[index], *id, "Cmd+{} opens the same page from the menu and the keyboard", index + 1);
        assert_eq!(shortcut(index), Some(format!("CmdOrCtrl+{}", index + 1)));
    }
    assert_eq!(shortcut(9), None);
}
