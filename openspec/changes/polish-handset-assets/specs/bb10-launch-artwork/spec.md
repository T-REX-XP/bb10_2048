# BB10 launch artwork

## Purpose

Give Tile Foundry sharp launcher artwork and a recognizable BlackCurrant startup screen on every BlackBerry 10 handset display family.

## ADDED Requirements

### Requirement: Device-sized launcher icons
The BAR SHALL include and register transparent 90, 96, 110, and 144 pixel square PNG launcher icons drawn from the same artwork.

#### Scenario: Open the handset Home screen
- **WHEN** BlackBerry 10 loads the app tile at the supported size for the handset
- **THEN** the BAR provides a correctly sized rendition of the Tile Foundry mark

### Requirement: BlackCurrant branded splash
The BAR SHALL register portrait and square startup PNGs containing the Tile Foundry logo and the BlackCurrant logo with the text “by BlackCurrant”. The launcher SHALL be able to display the splash during startup and yield to the playable board.

#### Scenario: Cold-start on a square or portrait handset
- **WHEN** the handset launches Tile Foundry from Home
- **THEN** its startup screen shows the application mark and BlackCurrant attribution before the game opens

### Requirement: Live surface compatibility
The board and touch controls SHALL fit the 540 × 960, 720 × 720, 720 × 1280, 768 × 1280, and 1440 × 1440 portrait or square surfaces used by BlackBerry 10 handset families.

#### Scenario: Play on a native or compatibility surface
- **WHEN** SDL exposes any listed surface size
- **THEN** the full board, score, status, and New game control fit and support the same gestures
