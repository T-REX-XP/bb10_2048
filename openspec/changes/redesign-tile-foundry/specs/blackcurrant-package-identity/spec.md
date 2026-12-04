# BlackCurrant package identity

## Purpose

Associate the app with BlackCurrant's package namespace and carry the same visual identity from the launcher to the game.

## ADDED Requirements

### Requirement: BlackCurrant package name
The ARM BAR SHALL declare `game2048.blackcurrant.cloud` as the package name and reference that name consistently in the application launcher.

#### Scenario: Build the renamed package
- **WHEN** a release or development BAR is built
- **THEN** its manifest and launch wrapper refer to the same new application identity

### Requirement: Consistent native artwork
The BAR SHALL register four launcher icon sizes and five handset splash sizes generated from the same app mark used in the header and About page. The native splash SHALL include the BlackCurrant mark and attribution.

#### Scenario: Launch from BB10 Home
- **WHEN** Navigator displays the app tile and startup art
- **THEN** both assets match the app's visual identity and the splash yields to the game when ready
