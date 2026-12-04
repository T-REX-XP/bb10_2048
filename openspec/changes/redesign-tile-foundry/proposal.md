# Proposal

## Why

Tile Foundry's current presentation has limited hierarchy and no app-wide navigation or theme controls. The app needs a distinct, readable game interface and a package identity under BlackCurrant's domain.

## What Changes

- Rebuild the game screen, introduce light and dark palettes, and add short tile-slide and merge animations.
- Add a BlackBerry-style top application menu with Settings and About pages. Save appearance and motion preferences locally.
- Create a new studio-aligned app mark and typography, with coordinated launcher icons and native splash images across all handset families.
- Package the redesign as `game2048.blackcurrant.cloud`.

## Capabilities

### New Capabilities

- `game-presentation` covers move feedback and the redesigned visual hierarchy.
- `bb10-app-navigation` covers menu access, Settings, About, and local preferences.
- `blackcurrant-package-identity` covers the new package name and launcher assets.

### Modified Capabilities

## Impact

The SDL renderer, move engine, artwork generator, packaging verifier, and documentation change. BB10 treats the reverse-domain package change as a separate install from the already published package.
