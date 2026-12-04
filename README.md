# Tile Foundry

Tile Foundry is a Rust number-merging puzzle for ARM BlackBerry 10 handsets. Swipe on the board to slide its tiles. Equal neighbors merge and add to your score. Reach 2048 and keep playing until the board has no moves left. Tap **New game** to start over.

| Handset family | Game and splash surface | Launcher tile |
| --- | --- | --- |
| Q5, Q10, Classic (Q20), Porsche Design P’9983 | 720 × 720 | 90 × 90 |
| Z30, Leap, Z3 compatibility mode | 720 × 1280 | 96 × 96 |
| Z3 physical display | 540 × 960 | 96 × 96 |
| Z10 and Porsche Design P’9982 | 768 × 1280 | 110 × 110 |
| Passport and Passport Silver Edition | 1440 × 1440 | 144 × 144 |

The game follows the handset's SDL surface size. BlackBerry 10 selects the launcher tile and **by BlackCurrant** splash from the native BAR manifest. The development build targets BlackBerry 10.3.x. See [BlackBerry 10 UI Guidelines](https://developer.blackberry.com/devzone/files/design/bb10/UI_Guidelines_BlackBerry_10.pdf).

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

Run `cargo test --locked` to check the Rust game rules, swipe mapping, and rendering on the handset-sized surfaces. The BAR build checks every launch image's manifest entry, dimensions, and digest. To regenerate the artwork, install `rsvg-convert` and DejaVu Sans, then run `python3 scripts/render-artwork.py`.

The BAR is unsigned. The upstream development install workflow uses a BB10 handset in Development Mode with SSH and access to its installer service. Use the `Package-Name` and `Package-Id` printed by the build with that workflow. See [bb10-rust device install notes](https://github.com/p4r4d0xb0x/bb10-rust/blob/4d7ffe2a099f9b02398385e58b62b02e2405232b/docs/05-device-notes.md).

For a handset smoke test, check the Tile Foundry icon in Home and launch the app to see the BlackCurrant splash. Swipe in all four directions, tap **New game**, then minimize, resume, and relaunch. Check that the board and controls fit the screen and respond to touch.

## Build inputs

The build reuses the `bb10-rust` target specification, ARM entry point, linker script, ELF normalization and BAR packer. See [Third-party components](THIRD-PARTY.md) for the corresponding source revisions and licenses.
