# Proposal

## Why

Tile Foundry currently builds with a local BB10 SDK. GitHub Actions should verify the game and produce downloadable ARM packages from repository revisions.

## What Changes

- Run host tests and package the ARM BAR on GitHub-hosted runners for branch pushes, pull requests, and manual builds.
- Publish the verified unsigned ARM BAR and its SHA-256 checksum as GitHub Release assets for version tags.

## Capabilities

### New Capabilities

- `bb10-build-release` covers automated checks, downloadable build artifacts, and publication from version tags.

### Modified Capabilities

## Impact

The workflow reuses the project Dockerfile, ARM build, and BAR verifier. It supplies link-time SDK libraries from a pinned public image and uses the built-in GitHub token for release publication.
