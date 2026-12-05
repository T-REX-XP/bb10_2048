# BB10 app navigation

## Purpose

Expose app-wide commands through the familiar BlackBerry top menu while keeping the game board available on return.

## ADDED Requirements

### Requirement: Top application menu
The app SHALL keep the application menu hidden until the player swipes down from the top edge. The open menu SHALL push the game content down and show About and Settings. Swiping up or tapping below the menu SHALL dismiss it.

#### Scenario: Visit Settings
- **WHEN** a player opens the top menu and taps Settings
- **THEN** the Settings page opens with a Back control that returns to the current game

### Requirement: Left game menu
The bottom-left menu control SHALL open a drawer from the left containing vertically stacked New game and Scores items. The drawer SHALL close when a player swipes it left, taps the close control, or taps outside it.

#### Scenario: Start a new game
- **WHEN** a player opens the left drawer and taps New game
- **THEN** the menu closes and a fresh board opens with the current score reset

#### Scenario: View scores
- **WHEN** a player opens the left drawer and taps Scores
- **THEN** the Scores page shows the current score and the highest score saved locally, with a Back control that returns to the current game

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
