# macOS native design: requirement questions

Round 6 (branch `feature/macos-native-design`, from `feature/adblock-and-network`). The recommended option is already filled in after each `[Answer]:` tag. Change any you disagree with, or use X and your own words. Saying "use recommended" accepts the file as it stands.

## Background (what the choices depend on)

**What does not look native today**
- The sidebar has a blue-purple tint and a dot pattern. Mac sidebars are plain translucent material.
- Selected segments and hovered buttons get blue outlines. Mac controls use a white knob or a gray fill, with no outline.
- Pop-up menus show a single chevron and a gray highlight. Mac menus use a double chevron, a check mark on the left and an accent-colored highlight.
- Every card has a border and a shadow. System Settings uses a soft gray group with no border and inset hairlines.
- About 20 different font sizes and 15 corner radii are written directly in the components, so pages do not quite match each other.
- The appearance switch and the brand line sit in the sidebar. Mac apps keep them in Settings and About.

**Limits**
- The interface is Svelte inside a Tauri window, so controls are drawn to match macOS. They are not AppKit controls. The window, its translucency, the traffic lights, the right-click tray menu and the app menu are real.
- Apple's SF Symbols and San Francisco font files may not be bundled in a web interface. The font comes from the system through `-apple-system`, and icons are our own drawings in a similar style.
- No feature, setting or VPN behaviour changes in this round.

Extensions are carried over from earlier rounds: Security Baseline No, Property-Based Testing No, Resiliency Baseline No.

---

## Question 1
Which macOS look should the app follow?

A) Current macOS (26 and later): floating rounded sidebar, capsule buttons, larger corners, glass only on bars and menus *(recommended; it matches the macOS version on this Mac)*

B) Classic macOS (11 to 15): full-height sidebar, small rounded-rectangle buttons, tighter corners

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 2
Which accent color should buttons, selection and links use?

A) The accent color chosen in System Settings where the web view exposes it, otherwise system blue *(recommended)*

B) Always system blue

C) The current Waymark blue-purple

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 3
What happens to the brand elements?

A) Keep the ninja mascot and the world map on Home, in the menu bar popover and in the welcome tour. Remove the dotted sidebar and popover background, and move "Waymark by APZUR" to the bottom of Settings *(recommended)*

B) Keep everything where it is and restyle around it

C) Remove the mascot and the map as well

X) Other (please describe after [Answer]: tag below)

[Answer]: X. As A, but keep the dot pattern (user, 2026-12-29). Correction: the popover background had no dots any more (removed in 5d1230a), so this means the dotted sidebar and the dotted world maps.

## Question 4
How far should page layouts change?

A) Restyle, and rearrange where a Mac app would differ: a toolbar with the title and page actions, grouped lists like System Settings, tabs as segmented controls, dialogs as sheets, and the appearance switch in Settings. Every page keeps its place in the sidebar and every feature stays *(recommended)*

B) Colors, type and controls only; nothing moves

C) As A, and Settings also becomes its own window opened with Cmd+comma

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 5
"Menus" covers the menu bar popover, pop-up menus, the tray right-click menu and the menu at the top of the screen. What should change?

A) Restyle the popover like Control Center, restyle all pop-up menus, and add the pages with their shortcuts to a View menu at the top of the screen, plus Settings (Cmd+comma) in the app menu. This needs a small Rust change *(recommended)*

B) Restyle the popover and pop-up menus only; no Rust change

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 6
What should the Windows version look like?

A) It gets the same layout, but keeps its Windows font, solid backgrounds, window buttons and squarer corners *(recommended)*

B) The same Mac look on both

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 7
How often should I stop for approval in this round?

A) Once more: I write the requirements, the execution plan and the code plan together, you approve them, then I build and check every page before coming back *(recommended; a visual change is easiest to judge when it is on screen)*

B) After every stage and every unit, as the workflow normally does

X) Other (please describe after [Answer]: tag below)

[Answer]: A
