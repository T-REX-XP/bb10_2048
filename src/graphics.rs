use bbui_core::canvas::Canvas;

const EM: i32 = 48;
const GLYPHS: usize = 95;
const MEDIUM: &[u8; 95 + 95 * (28 * 30 + 56 * 60 + 112 * 120)] =
    include_bytes!("../assets/art/manrope-medium.bin");
const BOLD: &[u8; MEDIUM.len()] = include_bytes!("../assets/art/manrope-bold.bin");
const MARK: &[u8; 128 * 128 * 4] = include_bytes!("../assets/art/tile-mark.rgba");
const STUDIO: &[u8; 64 * 64 * 4] = include_bytes!("../assets/art/blackcurrant.rgba");

#[derive(Clone, Copy)]
pub enum Icon {
    NewGame,
    Scores,
    About,
    Settings,
    Menu,
    Back,
}

impl Icon {
    pub fn draw(self, cv: &mut Canvas<'_>, (x, y): (i32, i32), ink: u32) {
        // Each sheet is rasterized directly from the vector source for its display bucket.
        let (size, sheet): (usize, &[u8]) = match cv.w {
            0..=540 => (48, include_bytes!("../assets/art/menu-icons-48.bin")),
            541..=720 => (64, include_bytes!("../assets/art/menu-icons-64.bin")),
            721..=768 => (80, include_bytes!("../assets/art/menu-icons-80.bin")),
            _ => (96, include_bytes!("../assets/art/menu-icons-96.bin")),
        };
        let mask = &sheet[self as usize * size * size..][..size * size];
        let left = x - size as i32 / 2;
        let top = y - size as i32 / 2;
        for (dy, row) in mask.chunks_exact(size).enumerate() {
            for (dx, &alpha) in row.iter().enumerate() {
                blend_at(cv, left + dx as i32, top + dy as i32, ink, alpha);
            }
        }
    }
}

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
    for y in (rect.y + radius).max(0)..(rect.bottom() - radius).min(cv.h as i32) {
        fill_span(cv, y, rect.x, rect.right(), color);
    }

    // Work in 1/32-pixel units. The inner and outer arcs bound the one-pixel
    // transition. The covered spans stay opaque and one corner supplies all four.
    let r = radius * 32;
    let outer = r + 16;
    let inner = r - 16;
    for dy in 0..radius {
        let cy = r - dy * 32 - 16;
        let fringe = (r - bbui_core::canvas::isqrt(outer * outer - cy * cy)).max(0) / 32;
        let solid = (r - bbui_core::canvas::isqrt(inner * inner - cy * cy) + 15) / 32;
        let top = rect.y + dy;
        let bottom = rect.bottom() - 1 - dy;
        for dx in fringe..solid {
            let cx = r - dx * 32 - 16;
            let distance = bbui_core::canvas::isqrt(cx * cx + cy * cy);
            let alpha = (((outer - distance).clamp(0, 32) * 255 + 16) / 32) as u8;
            let left = rect.x + dx;
            let right = rect.right() - 1 - dx;
            blend_at(cv, left, top, color, alpha);
            blend_at(cv, right, top, color, alpha);
            blend_at(cv, left, bottom, color, alpha);
            blend_at(cv, right, bottom, color, alpha);
        }
        fill_span(cv, top, rect.x + solid, rect.right() - solid, color);
        fill_span(cv, bottom, rect.x + solid, rect.right() - solid, color);
    }
}

fn fill_span(cv: &mut Canvas<'_>, y: i32, left: i32, right: i32, color: u32) {
    let left = left.max(0);
    let right = right.min(cv.w as i32);
    if right > left && y >= 0 && y < cv.h as i32 {
        let row = y as usize * cv.stride;
        cv.px[row + left as usize..row + right as usize].fill(color);
    }
}

#[derive(Clone, Copy)]
pub enum Font {
    Medium,
    Bold,
}

impl Font {
    fn atlas(self) -> &'static [u8] {
        match self {
            Self::Medium => MEDIUM,
            Self::Bold => BOLD,
        }
    }

    pub fn width(self, label: &[u8], size: i32) -> i32 {
        label
            .iter()
            .map(|&letter| {
                let advance = self.atlas()[usize::from(letter.clamp(32, 126) - 32)];
                (i32::from(advance) * size + EM / 2) / EM
            })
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
        // All three coverage levels share the 48 px/em layout metrics.
        let (em, gw, gh, offset) = match size {
            1..=24 => (24, 28, 30, GLYPHS),
            25..=48 => (48, 56, 60, GLYPHS * (1 + 28 * 30)),
            _ => (96, 112, 120, GLYPHS * (1 + 28 * 30 + 56 * 60)),
        };
        let atlas = self.atlas();
        let step = (em << 8) / size;
        let origin = (step - 256) / 2;
        let height = (60 * size + EM - 1) / EM;
        let top = center_y - size / 2;
        for &letter in label {
            let index = usize::from(letter.clamp(32, 126) - 32);
            let metric = i32::from(atlas[index]);
            let advance = (metric * size + EM / 2) / EM;
            let width = ((metric + 2) * size + EM - 1) / EM;
            let glyph = &atlas[offset + index * gw * gh..][..gw * gh];
            for y in 0..height {
                let (y0, y1, fy) = sample_axis(origin + y * step, gh);
                let row0 = &glyph[y0 * gw..][..gw];
                let row1 = &glyph[y1 * gw..][..gw];
                for dx in 0..width {
                    let (x0, x1, fx) = sample_axis(origin + dx * step, gw);
                    let upper = u32::from(row0[x0]) * (256 - fx) + u32::from(row0[x1]) * fx;
                    let lower = u32::from(row1[x0]) * (256 - fx) + u32::from(row1[x1]) * fx;
                    let alpha = ((upper * (256 - fy) + lower * fy + 32768) >> 16) as u8;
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

fn sample_axis(position: i32, limit: usize) -> (usize, usize, u32) {
    let position = position.clamp(0, ((limit - 1) << 8) as i32) as usize;
    let lower = position >> 8;
    (lower, (lower + 1).min(limit - 1), (position & 255) as u32)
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

#[cfg(test)]
mod tests {
    use super::*;
    use bbui_core::color::rgb;

    #[test]
    fn rounded_corner_blends_symmetrically_without_touching_padding() {
        let paper = rgb(255, 255, 255);
        let ink = rgb(0, 0, 0);
        let mut pixels = [paper; 24 * 20];
        let mut cv = Canvas {
            w: 20,
            h: 20,
            stride: 24,
            px: &mut pixels,
        };
        box_fill(&mut cv, Rect::new(0, 0, 20, 20), 8, ink);
        let top = &cv.px[..20];
        assert_eq!(top[0], paper);
        assert_eq!(top[10], ink);
        assert!(top.iter().any(|&pixel| pixel != ink && pixel != paper));
        assert!(top.iter().eq(top.iter().rev()));
        assert_eq!(top, &cv.px[19 * 24..19 * 24 + 20]);
        assert!(cv.px.chunks_exact(24).all(|row| row[20..] == [paper; 4]));
    }

    #[test]
    fn text_retains_partial_coverage_at_caption_tile_and_passport_sizes() {
        let paper = rgb(255, 255, 255);
        let ink = rgb(0, 0, 0);
        let mut pixels = [paper; 168 * 192];
        for size in [21, 42, 74, 148] {
            let mut cv = Canvas::new(168, 192, &mut pixels);
            cv.px.fill(paper);
            Font::Bold.center(&mut cv, (84, 96), b"2", size, ink);
            assert!(cv.px.contains(&ink));
            assert!(cv.px.iter().any(|&pixel| pixel != ink && pixel != paper));
        }
    }
}
