# BB10 game app

## Purpose

Make the tile puzzle playable as a native development app on ARM BlackBerry 10 touchscreens.

## ADDED Requirements

### Requirement: Play by touch
The app SHALL translate a single swipe that begins on the board into one move along its dominant axis. A short tap on New game SHALL reset the current game.

#### Scenario: Make a move
- **WHEN** a player swipes up, down, left, or right starting on the board
- **THEN** the app attempts exactly one move in that direction after release

#### Scenario: Tap New game
- **WHEN** a player taps New game and releases within the control
- **THEN** the app starts a fresh game and refreshes the board and score

### Requirement: Display playable layout
The app SHALL display the score, all 16 cells, game status, and New game control on the Q10, Classic (Q20), Passport, Z10, and Z30 native display sizes.

#### Scenario: Display a new board
- **WHEN** the app starts on a square or portrait surface
- **THEN** the full board, score, status, and reset control are visible together

### Requirement: Produce a native development BAR
The build SHALL package the ARM QNX executable, launcher icon, and SDL runtime dependencies as a BlackBerry 10 development BAR.

#### Scenario: Package with required inputs
- **WHEN** the build runs with the required ARM target libraries and host tools
- **THEN** the output is a BAR containing a QNX ELF entry point, launch wrapper, manifest, icon, and runtime libraries
