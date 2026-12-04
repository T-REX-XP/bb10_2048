use bbui_core::canvas::Canvas;

const GLYPH_W: usize = 56;
const GLYPH_H: usize = 60;
const EM: i32 = 48;
const CELL: usize = 1 + GLYPH_W * GLYPH_H;
const MEDIUM: &[u8] = include_bytes!("../assets/art/manrope-medium.bin");
const BOLD: &[u8] = include_bytes!("../assets/art/manrope-bold.bin");
const MARK: &[u8; 128 * 128 * 4] = include_bytes!("../assets/art/tile-mark.rgba");
const STUDIO: &[u8; 64 * 64 * 4] = include_bytes!("../assets/art/blackcurrant.rgba");

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(self) -> i32 {
        self.y + self.h
    }
    pub fn center(self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    pub fn contains(self, (x, y): (i32, i32)) -> bool {
        (self.x..self.right()).contains(&x) && (self.y..self.bottom()).contains(&y)
    }
    pub fn inset(self, amount: i32) -> Self {
        Self::new(
            self.x + amount,
            self.y + amount,
            self.w - 2 * amount,
            self.h - 2 * amount,
        )
    }
}

pub fn box_fill(cv: &mut Canvas<'_>, rect: Rect, radius: i32, color: u32) {
    let radius = radius.min(rect.w / 2).min(rect.h / 2).max(0);
    for y in rect.y.max(0)..rect.bottom().min(cv.h as i32) {
        let edge = (rect.y + radius - y - 1)
            .max(y - (rect.bottom() - radius))
            .max(0);
        let cut = if edge == 0 {
            0
        } else {
            radius - bbui_core::canvas::isqrt(radius * radius - edge * edge)
        };
        let left = (rect.x + cut).max(0);
        let right = (rect.right() - cut).min(cv.w as i32);
        if right > left {
            let row = y as usize * cv.stride;
            cv.px[row + left as usize..row + right as usize].fill(color);
        }
    }
}

#[derive(Clone, Copy)]
pub enum Font {
    Medium,
    Bold,
}

impl Font {
    fn glyph(self, character: u8) -> &'static [u8] {
        let index = usize::from(character.clamp(32, 126) - 32) * CELL;
        let atlas = match self {
            Self::Medium => MEDIUM,
            Self::Bold => BOLD,
        };
        &atlas[index..index + CELL]
    }

    pub fn width(self, label: &[u8], size: i32) -> i32 {
        label
            .iter()
            .map(|&letter| (i32::from(self.glyph(letter)[0]) * size + EM / 2) / EM)
            .sum()
    }

    pub fn draw(
        self,
        cv: &mut Canvas<'_>,
        (mut x, center_y): (i32, i32),
        label: &[u8],
        size: i32,
        color: u32,
    ) {
        if size <= 0 {
            return;
        }
        // The alpha atlas uses a shared baseline in a 60-pixel cell at 48 px/em.
        let height = (GLYPH_H as i32 * size + EM - 1) / EM;
        let top = center_y - size / 2;
        for &letter in label {
            let glyph = self.glyph(letter);
            let advance = (i32::from(glyph[0]) * size + EM / 2) / EM;
            let width = ((i32::from(glyph[0]) + 2) * size + EM - 1) / EM;
            for y in 0..height {
                let source_y = (y * EM / size) as usize;
                for dx in 0..width {
                    let source_x = ((dx * EM / size) as usize).min(GLYPH_W - 1);
                    let alpha = glyph[1 + source_y * GLYPH_W + source_x];
                    blend_at(cv, x + dx, top + y, color, alpha);
                }
            }
            x += advance;
        }
    }

    pub fn center(
        self,
        cv: &mut Canvas<'_>,
        point: (i32, i32),
        label: &[u8],
        size: i32,
        color: u32,
    ) {
        self.draw(
            cv,
            (point.0 - self.width(label, size) / 2, point.1),
            label,
            size,
            color,
        );
    }
}

pub fn blend_at(cv: &mut Canvas<'_>, x: i32, y: i32, color: u32, alpha: u8) {
    if alpha == 0 || x < 0 || y < 0 || x >= cv.w as i32 || y >= cv.h as i32 {
        return;
    }
    let pixel = &mut cv.px[y as usize * cv.stride + x as usize];
    *pixel = bbui_core::color::blend(*pixel, bbui_core::color::with_alpha(color, alpha));
}

pub fn mark(cv: &mut Canvas<'_>, rect: Rect, studio: bool) {
    let (source, side): (&[u8], usize) = if studio { (STUDIO, 64) } else { (MARK, 128) };
    for y in 0..rect.h {
        let sy = y as usize * side / rect.h as usize;
        for x in 0..rect.w {
            let sx = x as usize * side / rect.w as usize;
            let offset = (sy * side + sx) * 4;
            let color =
                u32::from_le_bytes([source[offset], source[offset + 1], source[offset + 2], 255]);
            blend_at(cv, rect.x + x, rect.y + y, color, source[offset + 3]);
        }
    }
}

pub fn line(cv: &mut Canvas<'_>, from: (i32, i32), to: (i32, i32), thickness: i32, color: u32) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let steps = dx.abs().max(dy.abs()).max(1);
    for step in 0..=steps {
        let x = from.0 + dx * step / steps;
        let y = from.1 + dy * step / steps;
        box_fill(
            cv,
            Rect::new(x - thickness / 2, y - thickness / 2, thickness, thickness),
            thickness / 2,
            color,
        );
    }
}
