#!/usr/bin/env python3
"""Run the pinned bb10-rust packer with Tile Foundry's native launch artwork."""

import argparse
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from xml.etree import ElementTree as ET

from launch_assets import ARCHITECTURE, DESCRIPTOR, ICONS, MIN_OS, PACKAGE, SPLASHES, manifest_line


def write_descriptor(path, version):
    release, build = version.rsplit('.', 1)
    root = ET.Element('qnx', xmlns='http://www.qnx.com/schemas/application/1.0')
    for field, value in (
        ('id', PACKAGE), ('name', 'Tile Foundry'), ('versionNumber', release),
        ('buildId', build), ('author', 'BlackCurrant'), ('osVersion', MIN_OS),
    ):
        ET.SubElement(root, field).text = value

    window = ET.SubElement(root, 'initialWindow')
    ET.SubElement(window, 'aspectRatio').text = 'portrait'
    ET.SubElement(window, 'autoOrients').text = 'false'
    target = ET.SubElement(root, 'configuration', name='Device')
    ET.SubElement(target, 'platformArchitecture').text = ARCHITECTURE
    ET.SubElement(target, 'asset', path='tile-foundry', entry='true', type='Qnx/Elf').text = 'tile-foundry'
    ET.SubElement(root, 'permission', system='true').text = 'run_native'

    for field, images in (('icon', ICONS), ('splashScreens', SPLASHES)):
        group = ET.SubElement(root, field)
        for asset, (width, height) in images.items():
            name = Path(asset).name
            ET.SubElement(group, 'image', type=f'{width}x{height}').text = name
            ET.SubElement(root, 'asset', path=name).text = name

    ET.indent(root, space='  ')
    ET.ElementTree(root).write(path, encoding='utf-8', xml_declaration=True)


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
        'BlackBerry 10/10.0.9.0': f'BlackBerry 10/{MIN_OS}',
        '    ("config/icon.png", icon, 0o644),\n': '',
        'f"Entry-Point: app/native/{ARGS.name}" + (".sh" if not ARGS.no_wrapper else ""),':
            'f"Entry-Point: LD_LIBRARY_PATH={appdir}/lib:{ARGS.libpath_extra} app/native/{ARGS.name}",',
        '    M.append(f"Archive-Asset-SHA-512-Digest: {digest(data)}")':
            '    M.append(f"Archive-Asset-SHA-512-Digest: {digest(data)}")\n'
            '    if name == f"native/{ARGS.name}":\n'
            '        M.append("Archive-Asset-Type: Qnx/Elf")',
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
        options = argparse.ArgumentParser(add_help=False)
        options.add_argument('--ver', required=True)
        version = options.parse_known_args(arguments)[0].ver
        descriptor = Path(directory) / 'bar-descriptor.xml'
        write_descriptor(descriptor, version)
        subprocess.run([sys.executable, str(packer), '--pkg', PACKAGE, '--no-wrapper', *arguments,
                        '--asset', f'{descriptor}:{DESCRIPTOR}'], check=True)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:])
