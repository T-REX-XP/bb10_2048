# BB10 app navigation

## Purpose

Expose app-wide commands through the familiar BlackBerry top menu while keeping the game board available on return.

## ADDED Requirements

### Requirement: Top application menu
The app SHALL keep the application menu hidden until the player swipes down from the top edge. The open menu SHALL appear above the title bar, push the game content down, and show About on the left and Settings on the right. Swiping up or tapping below the menu SHALL dismiss it.

#### Scenario: Visit Settings
- **WHEN** a player opens the top menu and taps Settings
- **THEN** the Settings page opens with a Back control that returns to the current game

### Requirement: Save appearance and motion preferences
Settings SHALL provide Light and Dark themes and a reduced-motion option. Changes SHALL apply immediately and persist across relaunches in the app's local storage.

#### Scenario: Relaunch in the chosen theme
- **WHEN** a player selects Dark, exits, and reopens the app
- **THEN** the app opens in Dark and retains the chosen motion preference

### Requirement: Identify the application
The About page SHALL identify Tile Foundry and BlackCurrant, show the packaged version, and explain how to play.

#### Scenario: Open About from the menu
- **WHEN** a player selects About
- **THEN** the page shows the app identity and version with a Back control
