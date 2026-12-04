# Tile puzzle

## Purpose

Provide a repeatable, single-player number puzzle driven by directional moves on a four-by-four board.

## ADDED Requirements

### Requirement: Start a board
A new game SHALL initialize a 4×4 board with two distinct tiles valued 2 or 4 and a score of zero.

#### Scenario: Start or restart
- **WHEN** a player opens the game or selects New game
- **THEN** a fresh, playable board and a zero score appear

### Requirement: Slide and merge tiles
A directional move SHALL compress each line toward the chosen edge and merge equal neighbors once per tile, starting nearest that edge. The score SHALL increase by the sum of the resulting merged values.

#### Scenario: Multiple merges in one line
- **WHEN** a row containing 2, 2, 2, 2 moves left
- **THEN** the row becomes 4, 4, empty, empty before spawning, and the score increases by 8

### Requirement: Spawn after movement
A move that changes the board SHALL spawn one tile on a uniformly selected empty cell, with a 90 percent chance of a 2 and a 10 percent chance of a 4. A move that leaves the board unchanged SHALL preserve the board and score.

#### Scenario: Move into a wall without a merge
- **WHEN** every tile is already against the selected edge and no pairs can merge in that direction
- **THEN** the board and score remain as they were

### Requirement: Report the milestone and blocked board
The game SHALL report the first creation of a 2048 tile and allow further moves. It SHALL show when no move remains and allow a fresh start.

#### Scenario: Reach the goal
- **WHEN** two 1024 tiles merge
- **THEN** the game shows that 2048 was reached and accepts further legal moves

#### Scenario: Run out of moves
- **WHEN** the board is full and no orthogonally adjacent tiles share a value
- **THEN** the game shows that no moves remain and New game is available
