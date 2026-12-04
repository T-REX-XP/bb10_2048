use bbui_core::canvas::Canvas;
use bbui_core::color::rgb;
use bbui_core::font::{glyph, GLYPH_H, GLYPH_W, ROWS};

use crate::game::{Direction, Game};

const BACKGROUND: u32 = rgb(15, 20, 33);
const PANEL: u32 = rgb(24, 33, 51);
const EMPTY: u32 = rgb(35, 47, 69);
const INK: u32 = rgb(244, 249, 255);
const MUTED: u32 = rgb(161, 181, 207);
const MINT: u32 = rgb(136, 239, 191);

#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn contains(self, point: (i32, i32)) -> bool {
        let (x, y) = point;
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    fn centered(self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    fn draw(self, canvas: &mut Canvas<'_>, radius: i32, color: u32) {
        canvas.round_rect(self.x, self.y, self.w, self.h, radius, color);
    }
}

pub struct Layout {
    board: Rect,
    score: Rect,
    button: Rect,
    unit: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Move(Direction),
    Restart,
}

impl Layout {
    pub fn new(width: i32, height: i32) -> Self {
        let unit = (width.min(height) / 120).max(1);
        let side = (width - 10 * unit).min(height - 35 * unit) / 4 * 4;
        let x = (width - side) / 2;
        let y = (height - side - 35 * unit) / 2 + 17 * unit;
        Self {
            board: Rect {
                x,
                y,
                w: side,
                h: side,
            },
            score: Rect {
                x: x + side - 31 * unit,
                y: y - 14 * unit,
                w: 31 * unit,
                h: 11 * unit,
            },
            button: Rect {
                x: x + side - 31 * unit,
                y: y + side + 5 * unit,
                w: 31 * unit,
                h: 12 * unit,
            },
            unit,
        }
    }

    pub fn gesture(&self, start: (i32, i32), end: (i32, i32)) -> Option<Action> {
        let dx = end.0 - start.0;
        let dy = end.1 - start.1;
        let distance = dx.abs().max(dy.abs());
        if distance < 4 * self.unit {
            return (self.button.contains(start) && self.button.contains(end))
                .then_some(Action::Restart);
        }
        if !self.board.contains(start) {
            return None;
        }
        let direction = match (dx.abs() >= dy.abs(), dx > 0, dy > 0) {
            (true, false, _) => Direction::Left,
            (true, true, _) => Direction::Right,
            (false, _, true) => Direction::Down,
            (false, _, false) => Direction::Up,
        };
        Some(Action::Move(direction))
    }

    fn tile(&self, index: usize) -> Rect {
        let gap = self.unit;
        let size = (self.board.w - 5 * gap) / 4;
        Rect {
            x: self.board.x + gap + (index as i32 % 4) * (size + gap),
            y: self.board.y + gap + (index as i32 / 4) * (size + gap),
            w: size,
            h: size,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<'_>, game: &Game) {
        let unit = self.unit;
        let body = (unit / 3).max(1);
        canvas.fill(BACKGROUND);

        let x = self.board.x;
        let title_width = self.score.x - x - 2 * unit;
        let title = b"Tile Foundry";
        let title_size =
            (title_width / (title.len() as i32 * GLYPH_W as i32)).clamp(1, (unit / 2).max(1));
        let title_top = self.score.centered().1 - GLYPH_H as i32 * title_size / 2;
        text(canvas, (x, title_top), title, title_size, INK);

        self.score.draw(canvas, unit, PANEL);
        let (cx, cy) = self.score.centered();
        centered_text(
            canvas,
            (cx, cy - 2 * unit),
            b"SCORE",
            (unit / 5).max(1),
            MUTED,
        );
        let mut digits = [0; 20];
        let score = decimal(game.score(), &mut digits);
        let value_size =
            ((self.score.w - unit) / (score.len() as i32 * GLYPH_W as i32)).clamp(1, body);
        centered_text(canvas, (cx, cy + 2 * unit), score, value_size, INK);

        self.board.draw(canvas, 2 * unit, PANEL);
        for (index, &value) in game.cells().iter().enumerate() {
            let tile = self.tile(index);
            tile.draw(canvas, unit, tile_color(value));
            if value != 0 {
                let number = decimal(u64::from(value), &mut digits);
                let scale =
                    ((tile.w - 2 * unit) / (number.len() as i32 * GLYPH_W as i32)).clamp(1, unit);
                centered_text(canvas, tile.centered(), number, scale, BACKGROUND);
            }
        }

        let (status, detail, accent): (&[u8], &[u8], _) =
            match (game.is_blocked(), game.reached_goal()) {
                (true, true) => (b"No moves", b"2048 reached", MINT),
                (true, false) => (b"No moves", b"Try a new game", INK),
                (false, true) => (b"2048 reached", b"Keep merging", MINT),
                (false, false) => (b"Reach 2048", b"Swipe to merge", INK),
            };
        let status_size = ((self.button.x - x - unit) / (14 * GLYPH_W as i32)).clamp(1, body);
        text(canvas, (x, self.button.y), status, status_size, accent);
        text(
            canvas,
            (x, self.button.y + 6 * unit),
            detail,
            status_size,
            MUTED,
        );
        self.button.draw(canvas, unit, MINT);
        let button_scale = ((self.button.w - unit) / (8 * GLYPH_W as i32)).clamp(1, body);
        centered_text(
            canvas,
            self.button.centered(),
            b"New game",
            button_scale,
            BACKGROUND,
        );
    }
}

fn tile_color(value: u32) -> u32 {
    match value {
        0 => EMPTY,
        2 => rgb(183, 197, 226),
        4 => rgb(143, 190, 245),
        8 => rgb(114, 223, 229),
        16 => rgb(133, 230, 199),
        32 => rgb(164, 232, 147),
        64 => rgb(219, 234, 134),
        128 => rgb(249, 220, 118),
        256 => rgb(252, 183, 118),
        512 => rgb(250, 150, 146),
        1024 => rgb(224, 155, 234),
        _ => MINT,
    }
}

fn decimal(mut value: u64, buffer: &mut [u8; 20]) -> &[u8] {
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            return &buffer[start..];
        }
    }
}

fn centered_text(
    canvas: &mut Canvas<'_>,
    center: (i32, i32),
    label: &[u8],
    scale: i32,
    color: u32,
) {
    let x = center.0 - label.len() as i32 * GLYPH_W as i32 * scale / 2;
    let y = center.1 - GLYPH_H as i32 * scale / 2;
    text(canvas, (x, y), label, scale, color);
}

fn text(canvas: &mut Canvas<'_>, origin: (i32, i32), label: &[u8], scale: i32, color: u32) {
    let (mut x, y) = origin;
    for &byte in label {
        if let Some(bitmap) = glyph(byte) {
            for gy in 0..GLYPH_H {
                for gx in 0..GLYPH_W {
                    if bitmap[gy * ROWS + gx / 8] & (0x80 >> (gx % 8)) != 0 {
                        canvas.fill_rect(
                            x + gx as i32 * scale,
                            y + gy as i32 * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
        x += GLYPH_W as i32 * scale;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn gestures_choose_dominant_axis_and_reset_only_on_tap() {
        let layout = Layout::new(720, 720);
        let (x, y) = layout.board.centered();
        for (dx, dy, direction) in [
            (-100, 20, Direction::Left),
            (85, -30, Direction::Right),
            (-30, -85, Direction::Up),
            (-40, 100, Direction::Down),
            (80, -80, Direction::Right),
        ] {
            assert_eq!(
                layout.gesture((x, y), (x + dx, y + dy)),
                Some(Action::Move(direction))
            );
        }
        let button = layout.button.centered();
        assert_eq!(layout.gesture(button, button), Some(Action::Restart));
        assert_eq!(layout.gesture(button, (x, y)), None);
        assert_eq!(layout.gesture((x, y), (x + 1, y + 1)), None);
    }

    #[test]
    fn square_and_portrait_surfaces_fit_and_render_with_padding() {
        for (width, height) in [
            (720, 720),
            (768, 1280),
            (720, 1280),
            (1440, 1440),
            (540, 960),
        ] {
            let layout = Layout::new(width, height);
            for rect in [layout.board, layout.score, layout.button] {
                assert!(rect.x >= 0 && rect.x + rect.w <= width);
                assert!(rect.y >= 0 && rect.y + rect.h <= height);
            }
            assert!(layout.score.y + layout.score.h < layout.board.y);
            assert!(layout.board.y + layout.board.h < layout.button.y);
            assert!(layout.button.h >= 48);
            let button = layout.button.centered();
            assert_eq!(layout.gesture(button, button), Some(Action::Restart));
            let (x, y) = layout.board.centered();
            assert_eq!(
                layout.gesture((x, y), (x, y - 6 * layout.unit)),
                Some(Action::Move(Direction::Up))
            );
            for index in 0..16 {
                let tile = layout.tile(index);
                assert!(layout.board.contains((tile.x, tile.y)));
                assert!(layout
                    .board
                    .contains((tile.x + tile.w - 1, tile.y + tile.h - 1)));
            }
            let stride = width as usize + 8;
            let mut pixels = std::vec![0; stride * height as usize];
            let mut canvas = Canvas {
                w: width as usize,
                h: height as usize,
                stride,
                px: &mut pixels,
            };
            layout.draw(&mut canvas, &Game::new(1));
            assert!(pixels.contains(&MINT));
            assert!(pixels.contains(&EMPTY));
        }
    }
}
