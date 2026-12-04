# Design

## Context

Tile Foundry runs through the BB10 SDL driver at the reported display size. Its upstream BAR packer currently registers one launcher PNG and no splash screens. BlackBerry publishes four launcher icon sizes and requires splash images to be registered for size-based selection.

## Decisions

- Draw the launcher geometry as a shared vector and render separate PNGs at the four BB10 icon sizes. Compose each splash at its target aspect and resolution using the same game mark and the existing BlackCurrant studio mark.
- Use Navigator's native launch artwork metadata. Compare the manifest against an equivalent package emitted by the BlackBerry SDK and keep startup free of an artificial delay.
- Keep rendering and touch handling tied to the live SDL surface. Refine the layout's readable type and touch sizing and test each square, portrait, and Z3 compatibility surface.
- Validate every packaged artwork path, pixel dimension, and manifest size selector through the same verifier used by CI.

## Risks / Trade-offs

- The Z3 can report a 720 × 1280 compatibility surface. Provide assets and test layouts for both that and its physical 540 × 960 size.
- Host rendering and package checks cannot establish whether a physical device displays the splash. Record that check separately.
