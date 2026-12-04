# Third-party components

- `bb10-sdl` and `bbui-core` are available under the MIT or Apache 2.0 licenses. Their source and license files are in [bb10-rust at 4d7ffe2](https://github.com/p4r4d0xb0x/bb10-rust/tree/4d7ffe2a099f9b02398385e58b62b02e2405232b).
- `libSDL12.so` is dynamically linked and distributed under the LGPL 2.1. The default binary comes from Term49. Its corresponding source and build files are in [mordak/SDL at 821bb63](https://github.com/mordak/SDL/tree/821bb639eda473a9c2219489bb18b1b7f47dab7e).
- `libTouchControlOverlay.so` is distributed under Apache 2.0. The default binary comes from Term49. Its source is in [BlackBerry TouchControlOverlay at d7f5318](https://github.com/blackberry/TouchControlOverlay/tree/d7f53181e6aa6df31ff62d130b0dc7d1ff5aed5c).
- [Term49 at a02f062](https://github.com/BerryFarm/Term49/tree/a02f06232c3af9781d4a7f70ed5939e7447825f7) publishes the two binaries under `external/lib/` and pins their source submodules. A compatible rebuild can be substituted through `BB10_SDL_LIB` when packaging the game.
- Manrope is distributed under the SIL Open Font License 1.1. The source font and license come from [Google Fonts at 3e6a55c](https://github.com/google/fonts/tree/3e6a55cf5c3a745ae5a90fef4229e9bcb8f1352a/ofl/manrope). Tile Foundry packages prerendered glyph coverage for the two weights used in the UI.
