# Design

## Context

The workspace starts empty. The supplied `bb10-rust` project provides a Rust-to-QNX linker pipeline, SDL PlayBook bindings, and an ARM development BAR packer. The local BB10 SDK supplies ARM QNX libc and socket libraries. Term49 publishes the two SDL runtime libraries and their source references.

## Goals

- Make the rules and layout verifiable with ordinary host Cargo tests.
- Keep device runtime code allocation-free and reuse the upstream QNX and SDL pipeline.

## Decisions

- Compile the rules and view as `no_std` modules shared with the host test binary. Seed a small per-game generator from QNX time and use an explicit seed in tests.
- Render a distinct dark, high-contrast interface with the upstream bitmap font. Size the layout to the actual SDL surface, use its pitch for drawing, and refresh after state changes.
- Interpret each touch as a press and release pair. The initial hit target distinguishes a board swipe from a New game tap.
- Build with `bb10-rust` at a fixed revision and reuse its ELF normalizers and BAR packer. Fetch a fixed Term49 revision for the SDL libraries or accept a local override. Keep third-party binaries and generated files out of source control.
- Use a Linux Rust container on Windows with the local NDK target directory mounted read-only. The upstream Rust linker and LLVM assembler provide the cross-build tools.

## Risks / Trade-offs

- BlackBerry 10 rendering depends on the device SDL driver. Verify the ELF, manifest, and layout locally and document the handset smoke test.
- Rust's custom-target and `build-std` interfaces change over time. Pin the verified compiler and keep compatibility adjustments in the build wrapper.
