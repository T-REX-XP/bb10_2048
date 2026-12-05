# Design

## Context

BBM-Go uses Cascades `Menu.definition` and a dedicated `SettingsPage`, sets `VisualStyle` centrally, and declares four launcher icon sizes plus a mix of portrait, square, and landscape splashes. Tile Foundry is a portrait SDL application, so it can reproduce the top-menu behavior using its SDL Navigator event and use artwork sized for its portrait and square surfaces. [BBM-Go](https://github.com/T-REX-XP/bbm-go) · [BlackBerry UI Guidelines](https://developer.blackberry.com/devzone/files/design/bb10/UI_Guidelines_BlackBerry_10.pdf#page=81)

## Design decisions

- Use a warm paper light theme and aubergine dark theme with violet as the shared action color. Give tile ranks a numbered progression from pale stone through lilac and warm copper to the violet goal. Use Manrope for both the screen and splash.
- Let the square board dominate the title-free game screen. Keep the score and instructions close to the board. Follow BBM-Go's separation of navigation and app-wide actions with a left drawer for New game and Scores and a top swipe menu for Settings and About. Give Scores, Settings, and About the same shell and explicit Back control.
- Reuse the studio mark with a new Tile Foundry mark formed from four cut tiles. Use the same silhouette on the icon, splash, header, and About page. Derive PNGs and runtime masks from their vector sources.
- Capture tile destinations directly from the move rules so animation can follow the same merge path. Complete old motion immediately on new input and provide an instant-update choice.
- Store appearance and motion in an app-local file. Apply the theme to the entire interface in one redraw.
- Validate the manifest and launcher path for `game2048.blackcurrant.cloud`.

## Gameplay references

2048 provides a familiar swipe-to-slide interaction and Threes demonstrates how a board can carry the interface with few surrounding controls. Tile Foundry uses its own artwork, game chrome, typography, and colors. [2048](https://github.com/gabrielecirulli/2048) · [Threes](https://asherv.com/threes/)

## Verification

Verify square and portrait renders for both themes and the navigation pages, test input and animation state, and compare the archive's size-qualified manifest entries with the BB10 SDK packager. Confirm the new ID is accepted by the SDK. Actual handset startup, bezel gesture delivery, and frame timing require device verification.
