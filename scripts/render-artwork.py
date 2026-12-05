#!/usr/bin/env python3
"""Render BB10 launch PNGs, runtime artwork and Manrope glyph coverage."""

from io import BytesIO
from math import ceil
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw, ImageFont

from launch_assets import ICONS, SPLASHES


ASSETS = Path(__file__).resolve().parents[1] / 'assets'
ART = ASSETS / 'art'


def vector(svg, width, height):
    rendered = subprocess.run(['rsvg-convert', '--width', str(width), '--height', str(height)],
                              input=svg.encode(), stdout=subprocess.PIPE, check=True).stdout
    return Image.open(BytesIO(rendered)).convert('RGBA')


def font(size, weight):
    face = ImageFont.truetype(str(ART / 'Manrope.ttf'), size)
    face.set_variation_by_axes([weight])
    return face


def splash(width, height, app_mark, studio_mark):
    s = width / 720
    cx = width / 2
    cy = height / 2 - 32 * s
    background = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <defs>
    <radialGradient id="light" cx="45%" cy="35%" r="70%">
      <stop stop-color="#492f53"/><stop offset=".63" stop-color="#291e33"/>
      <stop offset="1" stop-color="#1b1521"/>
    </radialGradient>
  </defs>
  <rect width="100%" height="100%" fill="url(#light)"/>
  <g transform="translate({cx} {cy - 33*s}) scale({s}) rotate(-12)"
     fill="none" stroke="#9f78ab" stroke-width="1.5">
    <rect x="-157" y="-157" width="314" height="314" rx="58" opacity=".26"/>
    <rect x="-191" y="-191" width="382" height="382" rx="73" opacity=".16"/>
    <rect x="-223" y="-223" width="446" height="446" rx="86" opacity=".08"/>
  </g>
</svg>'''
    image = vector(background, width, height)
    mark_size = round(207 * s)
    image.alpha_composite(vector(app_mark, mark_size, mark_size),
                          (round(cx - mark_size / 2), round(cy - 138 * s)))
    draw = ImageDraw.Draw(image)
    draw.text((cx, cy + 132 * s), 'Tile Foundry', font=font(round(67 * s), 800),
              fill='#fff4f7', anchor='mm')
    credit = 'by BlackCurrant'
    credit_font = font(round(26 * s), 650)
    studio_size = round(37 * s)
    left = round(cx - (draw.textlength(credit, font=credit_font) + studio_size + 11 * s) / 2)
    credit_y = round(cy + 213 * s)
    image.alpha_composite(vector(studio_mark, studio_size, studio_size),
                          (left, credit_y - studio_size // 2))
    draw.text((left + studio_size + round(11 * s), credit_y), credit, font=credit_font,
              fill='#e8caed', anchor='lm')
    return image.convert('RGB')


def atlas(weight):
    letters = [chr(code) for code in range(32, 127)]
    metrics = font(48, weight)
    result = bytearray(ceil(metrics.getlength(letter)) for letter in letters)
    for size, width, height, baseline in ((24, 28, 30, 21), (48, 56, 60, 41), (96, 112, 120, 82)):
        face = font(size, weight)
        for letter in letters:
            glyph = Image.new('L', (width, height))
            ImageDraw.Draw(glyph).text((0, baseline), letter, font=face, fill=255, anchor='ls')
            result.extend(glyph.tobytes())
    return result


def render_menu_icons():
    source = (ART / 'menu-icons.svg').read_text(encoding='utf-8')
    for size in (48, 64, 80, 96):
        sheet = vector(source, size * 6, size)
        masks = [sheet.crop((index * size, 0, (index + 1) * size, size)).getchannel('A').tobytes()
                 for index in range(6)]
        (ART / f'menu-icons-{size}.bin').write_bytes(b''.join(masks))


def main():
    app_mark = (ART / 'tile-mark.svg').read_text(encoding='utf-8')
    studio_mark = (ART / 'blackcurrant.svg').read_text(encoding='utf-8')
    for path, (width, height) in ICONS.items():
        vector(app_mark, width, height).save(ASSETS / Path(path).name, optimize=True)
    for path, (width, height) in SPLASHES.items():
        splash(width, height, app_mark, studio_mark).save(ASSETS / Path(path).name, optimize=True)
    for basename, svg, size in [('tile-mark', app_mark, 128), ('blackcurrant', studio_mark, 64)]:
        (ART / f'{basename}.rgba').write_bytes(vector(svg, size, size).tobytes())
    for name, weight in [('medium', 550), ('bold', 800)]:
        (ART / f'manrope-{name}.bin').write_bytes(atlas(weight))
    render_menu_icons()


if __name__ == '__main__':
    main()
