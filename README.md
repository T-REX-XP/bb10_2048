# Tile Foundry

Tile Foundry is a Rust number-merging puzzle for ARM BlackBerry 10 handsets. Swipe on the board to slide its tiles. Equal neighbors merge and add to your score. Reach 2048 and keep playing until the board has no moves left. Tap **New game** to start over.

| Handset | Native game surface |
| --- | --- |
| Q10 and Classic (Q20) | 720 × 720 |
| Passport | 1440 × 1440 |
| Z10 | 768 × 1280 |
| Z30 | 720 × 1280 |

The app follows the handset's SDL surface size. The development build targets BlackBerry 10.3.x.

## Build the ARM BAR

Use Docker in Linux-container mode and a local BlackBerry 10 SDK target directory containing `libc.so.3` and `libsocket.so.3` for `armle-v7`. This PowerShell example uses the default SDK path on this machine.

```powershell
$sdkLibs = 'D:/bbndk/target_10_3_1_995/qnx6/armle-v7/lib'
docker build -t tile-foundry-bb10 .
docker run --rm `
  --mount "type=bind,source=$($PWD.Path),target=/work" `
  --mount "type=bind,source=$sdkLibs,target=/bb10-lib,readonly" `
  -e BB10_TARGET_LIB=/bb10-lib `
  tile-foundry-bb10 bash scripts/build-bb10.sh
```

The output is `dist/tile-foundry.bar`. The executable and compiler output are in `out/`. The build fetches pinned upstream tooling and SDL libraries into `.toolchain/`. To use your own SDL runtime, mount its directory and set `BB10_SDL_LIB` to that mount. It must contain `libSDL12.so` and `libTouchControlOverlay.so`.

## GitHub Actions

Branch pushes, pull requests, and manual runs of **Build and release BB10** run the host tests and build the ARM BAR. Download `tile-foundry-bb10-arm` from the workflow run for the BAR and its SHA-256 checksum. The hosted runner copies the two link libraries from a pinned [BB10 toolchain image](https://github.com/xiazy/blackberry10-toolchain).

Push a `vMAJOR.MINOR.PATCH` tag to publish an unsigned GitHub Release after the build passes. For example, pushing `v1.0.1` builds BAR version `1.0.1.0` and attaches `tile-foundry.bar` and `tile-foundry.bar.sha256` to the release. A manual run builds an artifact without publishing a release.

## Run and verify

Run `cargo test --locked` to check the Rust game rules, swipe mapping, and rendering on the handset-sized surfaces.

The BAR is unsigned. The upstream development install workflow uses a BB10 handset in Development Mode with SSH and access to its installer service. Use the `Package-Name` and `Package-Id` printed by the build with that workflow. See [bb10-rust device install notes](https://github.com/p4r4d0xb0x/bb10-rust/blob/4d7ffe2a099f9b02398385e58b62b02e2405232b/docs/05-device-notes.md).

For a handset smoke test, open Tile Foundry from Home, swipe in all four directions, tap **New game**, then minimize, resume, and relaunch the app. Check that the board and controls fit the screen and respond to touch.

## Build inputs

The build reuses the `bb10-rust` target specification, ARM entry point, linker script, ELF normalization and BAR packer. See [Third-party components](THIRD-PARTY.md) for the corresponding source revisions and licenses.
