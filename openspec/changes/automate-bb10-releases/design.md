# Design

## Context

The Docker build already produces and verifies a native ARM BAR given two SDK link libraries. The workflow can obtain those two files from the pinned public BB10 toolchain image and mount only their directory into the Rust builder.

## Decisions

- Use one workflow with test, package, and publish jobs so publication depends on the exact artifact produced in the same run.
- Run all jobs on GitHub-hosted Linux. Treat the SDK container as a source of files by copying the libraries out of a stopped container.
- Map `vMAJOR.MINOR.PATCH` to the BAR's four-part version and verify that version during packaging.
- Give release-write access only to the tag-gated publish job. Use GitHub CLI to publish the artifact on the existing tag.

## Risks / Trade-offs

- The SDK image is several gigabytes. Remove it after the copy to free runner space for Rust compilation.
- The published BAR uses the same unsigned development package format as local builds. Identify it as unsigned in the release notes.
