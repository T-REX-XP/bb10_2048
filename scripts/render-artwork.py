#!/usr/bin/env python3
"""Render independent launcher and startup PNGs with librsvg and DejaVu Sans."""

from pathlib import Path
import subprocess

from launch_assets import ICONS, SPLASHES


ASSETS = Path(__file__).resolve().parents[1] / 'assets'


def graphic(name, x, y, size):
    source = (ASSETS / 'art' / name).read_text(encoding='utf-8')
    _, _, body = source.partition('>')
    viewbox = 128 if name == 'tile-mark.svg' else 64
    return f'<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="0 0 {viewbox} {viewbox}">{body}'


def splash(width, height):
    scale = width / 720
    logo_size = 194 * scale
    center = width / 2
    logo_top = height / 2 - 180 * scale
    title_y = logo_top + 259 * scale
    credit_y = title_y + 83 * scale
    game_mark = graphic('tile-mark.svg', center - logo_size / 2, logo_top, logo_size)
    studio_mark = graphic('blackcurrant.svg', center - 106 * scale, credit_y - 26 * scale, 37 * scale)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <defs>
    <radialGradient id="halo">
      <stop stop-color="#252d49"/>
      <stop offset="1" stop-color="#0f1421"/>
    </radialGradient>
  </defs>
  <rect width="100%" height="100%" fill="#0f1421"/>
  <ellipse cx="{center}" cy="{logo_top + logo_size * .58}" rx="{width * .67}"
    ry="{width * .53}" fill="url(#halo)"/>
  {game_mark}
  <text x="{center}" y="{title_y}" text-anchor="middle" fill="#f4f9ff"
    font-family="DejaVu Sans" font-size="{56 * scale}" font-weight="bold">Tile Foundry</text>
  <path d="M{center - 22 * scale} {title_y + 25 * scale}h{44 * scale}" stroke="#88efbf"
    stroke-width="{3 * scale}" stroke-linecap="round"/>
  {studio_mark}
  <text x="{center - 58 * scale}" y="{credit_y}" fill="#ded7ef"
    font-family="DejaVu Sans" font-size="{22 * scale}">by <tspan font-weight="bold">BlackCurrant</tspan></text>
</svg>'''


def render(svg, output, width, height):
    subprocess.run(['rsvg-convert', '--width', str(width), '--height', str(height),
                    '--output', str(output)], input=svg.encode(), check=True)


def main():
    mark = (ASSETS / 'art' / 'tile-mark.svg').read_text(encoding='utf-8')
    for path, (width, height) in ICONS.items():
        render(mark, ASSETS / Path(path).name, width, height)
    for path, (width, height) in SPLASHES.items():
        render(splash(width, height), ASSETS / Path(path).name, width, height)


if __name__ == '__main__':
    main()
