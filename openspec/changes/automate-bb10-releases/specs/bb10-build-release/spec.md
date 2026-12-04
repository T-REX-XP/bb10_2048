# BB10 build and release

## Purpose

Provide verified, downloadable Tile Foundry packages from GitHub Actions and versioned releases.

## ADDED Requirements

### Requirement: Build and verify repository changes
The workflow SHALL run host tests, build and verify the ARM development BAR, and upload the BAR and its SHA-256 checksum for branch pushes, pull requests, and manual runs.

#### Scenario: Successful pull request build
- **WHEN** a pull request passes the host tests and package verification
- **THEN** its workflow run exposes the ARM BAR and checksum as an artifact

### Requirement: Publish releases from version tags
A pushed `vMAJOR.MINOR.PATCH` tag SHALL build the tagged code with BAR version `MAJOR.MINOR.PATCH.0` and publish a GitHub Release containing that run's verified BAR and matching checksum.

#### Scenario: Publish a verified version
- **WHEN** a version tag is pushed and its checks succeed
- **THEN** the tagged release exposes the verified unsigned ARM BAR and checksum

#### Scenario: Failed build or verification
- **WHEN** the tagged build's tests or package verification fail
- **THEN** the workflow leaves the GitHub Release unpublished
