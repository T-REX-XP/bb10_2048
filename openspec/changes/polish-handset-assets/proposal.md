# Proposal

## Why

A single launcher PNG leaves BlackBerry 10 handset families dependent on scaling and the OS currently shows its default splash. Tile Foundry needs sharper device-specific assets and a recognizable BlackCurrant launch screen.

## What Changes

- Render the Tile Foundry launcher mark in all four BB10 home-screen sizes.
- Add native splash images with the Tile Foundry mark, the BlackCurrant logo, and the text “by BlackCurrant”.
- Verify asset selection metadata and playable layouts for the full range of BB10 handset displays, including the Z3's physical display.

## Capabilities

### New Capabilities

- `bb10-launch-artwork` covers launcher icon sizes and branded splash images selected by the BB10 launcher.

### Modified Capabilities

## Impact

The asset generator, BAR packaging, validation, and handset coverage checks gain a shared description of the supported image sizes.
