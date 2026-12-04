#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."
root=$PWD
toolchain="$root/.toolchain"
upstream="$toolchain/bb10-rust"
upstream_rev=4d7ffe2a099f9b02398385e58b62b02e2405232b
term49_rev=a02f06232c3af9781d4a7f70ed5939e7447825f7
notices="$toolchain/licenses"
target_lib=$(realpath "${BB10_TARGET_LIB:?Set BB10_TARGET_LIB to the SDK armle-v7/lib directory}")
sdl_dir=$(realpath -m "${BB10_SDL_LIB:-$toolchain/sdl}")
nightly=nightly-2026-12-04
spec="$upstream/toolkit/spec"
app=tile-foundry
version="${BB10_VERSION:-1.0.0.0}"

for library in libc.so.3 libsocket.so.3; do
    test -f "$target_lib/$library" || { echo "Missing $target_lib/$library" >&2; exit 1; }
done

mkdir -p "$toolchain" "$sdl_dir" "$root/out" "$notices"
export CARGO_HOME="$toolchain/cargo"
export CARGO_TARGET_DIR="$toolchain/target"
export PATH="$CARGO_HOME/bin:$PATH"

if [[ ! -d "$upstream/.git" ]]; then
    git clone --quiet https://github.com/p4r4d0xb0x/bb10-rust.git "$upstream"
fi
git -C "$upstream" checkout --quiet --detach "$upstream_rev"

fetch() {
    local url=$1 destination=$2
    if [[ ! -s "$destination" ]]; then
        curl --fail --silent --show-error --location --retry 2 "$url" -o "$destination.tmp"
        mv -- "$destination.tmp" "$destination"
    fi
}

for library in libSDL12.so libTouchControlOverlay.so; do
    if [[ ! -s "$sdl_dir/$library" ]]; then
        if [[ -n ${BB10_SDL_LIB:-} ]]; then
            echo "Missing $sdl_dir/$library" >&2
            exit 1
        fi
        fetch \
            "https://raw.githubusercontent.com/BerryFarm/Term49/$term49_rev/external/lib/$library" \
            "$sdl_dir/$library"
    fi
done

fetch 'https://raw.githubusercontent.com/mordak/SDL/821bb639eda473a9c2219489bb18b1b7f47dab7e/COPYING' \
    "$notices/SDL-LGPL-2.1.txt"
fetch 'https://raw.githubusercontent.com/blackberry/TouchControlOverlay/d7f53181e6aa6df31ff62d130b0dc7d1ff5aed5c/LICENSE' \
    "$notices/TouchControlOverlay-Apache-2.0.txt"

llvm-mc-14 -triple armv7-unknown-none-gnueabi -filetype obj \
    -o "$root/out/entry.o" "$spec/entry_pic.s"

exports=()
for symbol in handleKeyboardEvent handle_virtualkeyboard_event indicate_event_input \
    lock_input unlock_input __register_frame_info __deregister_frame_info \
    __register_frame __deregister_frame _egl_tls _egl_default_context; do
    exports+=(-C "link-arg=--export-dynamic-symbol=$symbol")
done

# Let Cargo supply all Rust rlibs, including core and compiler-builtins. The
# start object, linker script, QNX PIE settings and ELF fixups come from bb10-rust.
cargo "+$nightly" rustc -Z unstable-options -Z json-target-spec -Z build-std=core \
    --locked --target "$spec/beacon-arm-pic.json" --release --bin "$app" \
    --message-format=json-render-diagnostics -- \
    -C "link-arg=$root/out/entry.o" \
    -C "link-arg=-T$spec/app.ld" \
    -C link-arg=-z -C link-arg=max-page-size=0x1000 \
    -C link-arg=--dynamic-linker=/usr/lib/ldqnx.so.2 -C link-arg=--pie \
    -C link-arg=--allow-shlib-undefined -C link-arg=--no-undefined-version \
    "${exports[@]}" \
    -C "link-arg=$target_lib/libc.so.3" -C "link-arg=$target_lib/libsocket.so.3" \
    -C "link-arg=$sdl_dir/libSDL12.so" \
    > "$root/out/cargo.jsonl"

executable=$(python3 - "$root/out/cargo.jsonl" "$app" <<'PY'
import json
import sys

with open(sys.argv[1]) as messages:
    for line in messages:
        message = json.loads(line)
        if message.get('executable') and message['target']['name'] == sys.argv[2]:
            print(message['executable'])
            break
    else:
        sys.exit('Cargo did not report the ARM executable')
PY
)
cp -- "$executable" "$root/out/$app"
python3 "$upstream/toolkit/elf/stripver.py" "$root/out/$app"
python3 "$upstream/toolkit/elf/fixphdr.py" "$root/out/$app"
python3 "$upstream/toolkit/elf/needed_path_to_soname.py" "$root/out/$app" libSDL12.so

# The upstream packer uses one name for both the display label and shell paths.
# Set the display label and system requirement while preserving its archive layout.
sed -e 's/Application-Name: {ARGS.name}/Application-Name: Tile Foundry/' \
    -e 's/Entry-Point-Name: {ARGS.name}/Entry-Point-Name: Tile Foundry/' \
    -e 's/Application-Description: {ARGS.name} (bb10-rust)/Application-Description: Swipe and merge tiles to reach 2048/' \
    -e 's@BlackBerry 10/10.0.9.0@BlackBerry 10/10.3.0.0@' \
    -e 's@z.writestr("META-INF/MANIFEST.MF", manifest)@z.writestr(zipfile.ZipInfo("META-INF/MANIFEST.MF", (2026, 1, 1, 0, 0, 0)), manifest, compress_type=zipfile.ZIP_DEFLATED)@' \
    "$upstream/toolkit/pack_bar.py" > "$root/out/pack-bar.py"

python3 "$root/out/pack-bar.py" --name "$app" --bin "$root/out/$app" \
    --pkg com.tilefoundry.game --author tilefoundry --orientation portrait \
    --ver "$version" --actions run_native \
    --icon "$root/assets/icon.png" --out "$root/dist" \
    --lib "$sdl_dir/libSDL12.so" --lib "$sdl_dir/libTouchControlOverlay.so" \
    --asset "$root/THIRD-PARTY.md:native/licenses/THIRD-PARTY.md" \
    --asset "$upstream/LICENSE-MIT:native/licenses/bb10-rust-MIT.txt" \
    --asset "$upstream/LICENSE-APACHE:native/licenses/bb10-rust-Apache-2.0.txt" \
    --asset "$notices/SDL-LGPL-2.1.txt:native/licenses/SDL-LGPL-2.1.txt" \
    --asset "$notices/TouchControlOverlay-Apache-2.0.txt:native/licenses/TouchControlOverlay-Apache-2.0.txt"

python3 "$root/scripts/verify-bar.py" "$root/dist/$app.bar" --version "$version"
