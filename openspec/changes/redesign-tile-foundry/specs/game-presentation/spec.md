# Game presentation

## Purpose

Make the number puzzle easy to read and let players see how each swipe changes the board.

## ADDED Requirements

### Requirement: Readable tile board
The gameplay screen SHALL display the full board, score, and current objective on every supported handset surface. The gameplay screen SHALL omit the title bar. Tiles SHALL identify values using readable numerals and a consistent color progression in both themes.

#### Scenario: Play on a square or portrait handset
- **WHEN** the player opens the game in either theme
- **THEN** the board and its controls fit the available surface and the score is visible

### Requirement: Motion communicates moves
The game SHALL animate tiles from their original cells to their destinations, emphasize the newly merged and spawned tiles, and offer reduced motion in Settings. Board updates SHALL remain responsive to successive swipes.

#### Scenario: Merge with reduced motion
- **WHEN** a swipe merges two tiles with reduced motion enabled
- **THEN** the game immediately shows the resulting board, score, and any milestone feedback
