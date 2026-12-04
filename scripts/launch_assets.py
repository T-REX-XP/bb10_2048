"""BB10 launch artwork catalog shared by the renderer, packer and verifier."""

ICON_SIZES = (90, 96, 110, 144)
SPLASH_SIZES = ((720, 720), (720, 1280), (768, 1280), (1440, 1440), (540, 960))
PACKAGE = 'game2048.blackcurrant.cloud'
ARCHITECTURE = 'armle-v7'
MIN_OS = '10.3.0.0'
DESCRIPTOR = 'native/bar-descriptor.xml'

ICONS = {f'native/icon-{size}.png': (size, size) for size in ICON_SIZES}
SPLASHES = {f'native/splash-{width}x{height}.png': (width, height) for width, height in SPLASH_SIZES}


def manifest_line(field, assets):
    entries = [f'{{{width}x{height}}}{path}' for path, (width, height) in sorted(assets.items())]
    return f'Entry-Point-{field}: ' + ':'.join(entries)
