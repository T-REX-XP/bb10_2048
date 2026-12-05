#!/usr/bin/env python3
"""Check the packaged entry point, runtime libraries and manifest digests."""

import argparse
import base64
import hashlib
from pathlib import Path
import re
import struct
import subprocess
import tempfile
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from launch_assets import ARCHITECTURE, DESCRIPTOR, ICONS, MIN_OS, PACKAGE, SPLASHES, manifest_line


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def readelf(path, *flags):
    return subprocess.check_output(['llvm-readelf-14', *flags, str(path)], text=True)


def verify_descriptor(data, manifest):
    root = ET.fromstring(data)
    ns = {'q': 'http://www.qnx.com/schemas/application/1.0'}
    require(root.tag == f'{{{ns["q"]}}}qnx', 'Invalid application descriptor root')
    for field, expected in (
        ('q:id', PACKAGE), ('q:configuration/q:platformArchitecture', ARCHITECTURE),
        ('q:osVersion', MIN_OS), ('q:initialWindow/q:aspectRatio', 'portrait'),
        ('q:initialWindow/q:autoOrients', 'false'), ('q:permission', 'run_native'),
    ):
        require(root.findtext(field, namespaces=ns) == expected, f'Invalid descriptor field {field}')
    release = root.findtext('q:versionNumber', namespaces=ns)
    build = root.findtext('q:buildId', namespaces=ns)
    require(f'Package-Version: {release}.{build}' in manifest, 'Descriptor version differs from the BAR')
    entry = root.find('q:configuration/q:asset[@entry="true"]', ns)
    require(entry is not None and entry.text == 'tile-foundry' and entry.get('type') == 'Qnx/Elf',
            'Descriptor must launch the native ELF')
    for field, images in (('icon', ICONS), ('splashScreens', SPLASHES)):
        declared = [(item.text, item.get('type')) for item in root.findall(f'q:{field}/q:image', ns)]
        expected = [(Path(asset).name, f'{width}x{height}') for asset, (width, height) in images.items()]
        require(declared == expected, f'Descriptor {field} differs from packaged artwork')


def main(path, version):
    binary = 'native/tile-foundry'
    assets = {
        binary,
        DESCRIPTOR,
        'native/lib/libSDL12.so',
        'native/lib/libTouchControlOverlay.so',
        'native/licenses/THIRD-PARTY.md',
        'native/licenses/bb10-rust-MIT.txt',
        'native/licenses/bb10-rust-Apache-2.0.txt',
        'native/licenses/SDL-LGPL-2.1.txt',
        'native/licenses/TouchControlOverlay-Apache-2.0.txt',
        'native/licenses/Manrope-OFL.txt',
    } | (ICONS | SPLASHES).keys()
    with ZipFile(path) as bar:
        require(bar.testzip() is None, 'BAR CRC check failed')
        require(set(bar.namelist()) == assets | {'META-INF/MANIFEST.MF'}, 'Incorrect BAR assets')
        manifest = bar.read('META-INF/MANIFEST.MF').decode()
        manifest_lines = manifest.splitlines()
        package_id = re.search(r'^Package-Id: (testDev_[\w-]+)\r?$', manifest, re.MULTILINE)
        require(package_id is not None, 'Missing package ID')
        app_lib = f'/apps/{PACKAGE}.{package_id[1]}/native/lib'
        for line in (
            f'Package-Architecture: {ARCHITECTURE}',
            f'Package-Name: {PACKAGE}',
            'Application-Name: Tile Foundry',
            f'Application-Requires-System: BlackBerry 10/{MIN_OS}',
            'Entry-Point-Name: Tile Foundry',
            'Entry-Point-Type: Qnx/Elf',
            f'Entry-Point: LD_LIBRARY_PATH={app_lib}:/proc/boot:/base/lib:/base/usr/lib:/usr/lib app/{binary}',
            manifest_line('Icon', ICONS),
            manifest_line('Splash-Screen', SPLASHES),
        ):
            require(line in manifest_lines, f'Missing manifest entry {line}')
        if version is not None:
            for scope in ('Package', 'Application'):
                require(f'{scope}-Version: {version}' in manifest_lines,
                        f'{scope} version does not match {version}')
        verify_descriptor(bar.read(DESCRIPTOR), manifest_lines)
        for asset in assets:
            digest = base64.urlsafe_b64encode(hashlib.sha512(bar.read(asset)).digest())
            entry = f'Archive-Asset-Name: {asset}\r\nArchive-Asset-SHA-512-Digest: '
            require(entry + digest.decode().rstrip('=') in manifest, f'Digest mismatch for {asset}')

        for asset, (width, height) in (ICONS | SPLASHES).items():
            png = bar.read(asset)
            require(len(png) > 25 and png[:16] == b'\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR',
                    f'{asset} is not a PNG')
            require(struct.unpack_from('>II', png, 16) == (width, height),
                    f'{asset} must be {width} × {height}')
            if asset in ICONS:
                require(png[25] == 6, f'{asset} must use RGBA transparency')
        require(bar.getinfo(binary).external_attr >> 16 & 0o111, 'Entry point is not executable')
        digest = base64.urlsafe_b64encode(hashlib.sha512(bar.read(binary)).digest()).decode().rstrip('=')
        require(f'Archive-Asset-Name: {binary}\r\nArchive-Asset-SHA-512-Digest: {digest}\r\n'
                'Archive-Asset-Type: Qnx/Elf\r\n' in manifest, 'Installer must mark the ELF executable')

        with tempfile.TemporaryDirectory() as tmp:
            executable = Path(bar.extract(binary, tmp))
            header = readelf(executable, '-h')
            require(re.search(r'Class:\s+ELF32', header) and re.search(r'Machine:\s+ARM\b', header),
                    'Expected a 32-bit ARM ELF')
            require(re.search(r'Type:\s+DYN\b', header), 'Expected a position-independent ELF')
            entry = re.search(r'Entry point address:\s+(0x[0-9a-fA-F]+)', header)
            require(entry and int(entry[1], 16) != 0, 'ELF has no entry point')
            headers = readelf(executable, '-l')
            require('/usr/lib/ldqnx.so.2' in headers, 'ELF is missing the QNX interpreter')
            dynamic = readelf(executable, '-d')
            dependencies = re.findall(r'\(NEEDED\).*?\[([^]]+)\]', dynamic)
            require({'libc.so.3', 'libSDL12.so'} <= set(dependencies), 'Missing QNX libc or SDL dependency')
            require(all('/' not in library for library in dependencies), 'ELF contains a host library path')
            require('(SONAME)' not in dynamic, 'Executable advertises a SONAME')

            symbols = readelf(executable, '-sW')
            require(re.search(r'\b_start$', symbols, re.MULTILINE), 'ELF is missing _start')
            exports = readelf(executable, '--dyn-syms', '--wide')
            for name in ('handleKeyboardEvent', 'handle_virtualkeyboard_event', 'indicate_event_input',
                         'lock_input', 'unlock_input', '__register_frame_info', '__deregister_frame_info',
                         '__register_frame', '__deregister_frame', '_egl_tls', '_egl_default_context'):
                require(re.search(rf'\bGLOBAL\s+DEFAULT\s+\d+\s+{name}$', exports, re.MULTILINE),
                        f'Missing SDL runtime callback {name}')

    print(f'Verified {path} ({Path(path).stat().st_size:,} bytes)')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bar', type=Path)
    parser.add_argument('--version', help='Expected package and application version')
    args = parser.parse_args()
    main(args.bar, args.version)
