#!/usr/bin/env python3
"""Run the pinned bb10-rust packer with Tile Foundry's native launch artwork."""

from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from launch_assets import ICONS, PACKAGE, SPLASHES, manifest_line


def main(upstream, arguments):
    assets = Path(__file__).resolve().parents[1] / 'assets'
    source = Path(upstream).read_text(encoding='utf-8')
    changes = {
        'assert pkg_name[:4] == "com.", "BB10 Package-Name must start with \'com.\'"':
            f'assert pkg_name == {PACKAGE!r}, "Unexpected Tile Foundry package name"',
        'Application-Name: {ARGS.name}': 'Application-Name: Tile Foundry',
        'Entry-Point-Name: {ARGS.name}': 'Entry-Point-Name: Tile Foundry',
        'Application-Description: {ARGS.name} (bb10-rust)':
            'Application-Description: Swipe and merge tiles to reach 2048',
        'BlackBerry 10/10.0.9.0': 'BlackBerry 10/10.3.0.0',
        '    ("config/icon.png", icon, 0o644),\n': '',
        '    "Entry-Point-Icon: config/icon.png",':
            '    ' + repr(manifest_line('Icon', ICONS)) + ',\n'
            '    ' + repr(manifest_line('Splash-Screen', SPLASHES)) + ',',
        'z.writestr("META-INF/MANIFEST.MF", manifest)':
            'z.writestr(zipfile.ZipInfo("META-INF/MANIFEST.MF", (2026, 1, 1, 0, 0, 0)), '
            'manifest, compress_type=zipfile.ZIP_DEFLATED)',
    }
    for before, after in changes.items():
        if source.count(before) != 1:
            raise SystemExit(f'Unexpected bb10-rust packer source for {before!r}')
        source = source.replace(before, after)

    for path in ICONS | SPLASHES:
        arguments.extend(['--asset', f'{assets / Path(path).name}:{path}'])

    with TemporaryDirectory() as directory:
        packer = Path(directory) / 'pack_bar.py'
        packer.write_text(source, encoding='utf-8')
        subprocess.run([sys.executable, str(packer), '--pkg', PACKAGE, *arguments], check=True)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:])
