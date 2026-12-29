# macOS native design: requirements

Round 6, branch `feature/macos-native-design`. Source: `macos-native-design-questions.md` (recommended answers, with the dot pattern kept).

## Intent
- **Request:** make every page and menu look like a native macOS app, following Apple's design guidance.
- **Type:** enhancement (visual). **Scope:** the whole interface plus the app menu. **Complexity:** moderate. **Depth:** standard.

## Functional requirements
- **FR1 Shell.** Floating rounded sidebar inside the window, with the dot pattern kept. A toolbar row holds the page title and page actions.
- **FR2 Color.** The accent follows System Settings where the web view exposes it, otherwise system blue. Green means on or healthy, red means destructive or failed, orange means warning. Light and dark both work.
- **FR3 Controls.** Capsule buttons with a gray fill, one accent-filled button per view, tinted red for destructive actions. Accent-colored switches, white-knob segmented controls, capsule search fields, pop-up buttons with a double chevron.
- **FR4 Pages.** Grouped lists with inset hairlines and no borders. Tabs become segmented controls. Every page keeps its place in the sidebar, and every feature and setting stays.
- **FR5 Settings.** Gains the appearance switch (System, Light, Dark) and the "Waymark by APZUR" line, both moved out of the sidebar.
- **FR6 Dialogs.** Styled as macOS sheets and alerts, with actions at the bottom right.
- **FR7 Menus.** Pop-up menus use translucent material, a check mark on the left and an accent highlight. The menu bar popover follows Control Center modules, with the dotted world map, mascot and map kept.
- **FR8 App menu (Mac only).** A View menu lists the pages with their shortcuts, and the app menu gains Settings (Cmd+comma). Edit and Window keep their standard items.
- **FR9 Windows.** Same layout, with the Windows font, solid backgrounds, window buttons and squarer corners kept.

## Non-functional requirements
- **NFR1** Text contrast at least 4.5:1. No text below 10px.
- **NFR2** Reduced motion and reduced transparency are respected. Keyboard use and screen reader labels keep working.
- **NFR3** Usable from the minimum window size (520 x 480).
- **NFR4** No change to VPN, networking or storage behaviour. No new dependencies. No bundled Apple fonts or symbols.
- **NFR5** Sizes, radii and colors come from shared tokens in `src/app.css`.
