# Proposal

## Why

Build an original number-merging puzzle for BlackBerry 10 that uses the supplied Rust toolchain and plays naturally on a touchscreen.

## What Changes

- Add **Tile Foundry**, a single-player 4×4 puzzle with swipe controls, merge scoring, a 2048 milestone, and a new-game control.
- Give the game its own high-contrast color palette, layout, and launcher icon.
- Add reproducible host checks and an ARM development BAR build using the upstream Rust and SDL pipeline.

## Capabilities

### New Capabilities

- `tile-puzzle` covers directional moves, spawning, scoring, win and loss feedback, and starting a new board.
- `bb10-game-app` covers touchscreen controls, board presentation, and development packaging for ARM BlackBerry 10.

### Modified Capabilities

## Impact

This initializes the empty workspace with a Rust crate, an ARM build wrapper, and a development BAR. Host tests use standard Cargo. The device build uses pinned `bb10-rust` tools, the BB10 target libraries, and the SDL runtime published by Term49.
