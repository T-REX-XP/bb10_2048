use bbui_core::{canvas::Canvas, color::rgb};

use crate::app::{Action, App, Menu, Page, Theme, MOVE_MS, REVEAL_MS, VERSION};
use crate::game::Direction;
use crate::graphics::{box_fill, mark, Font, Icon, Rect};

struct Palette {
    background: u32,
    surface: u32,
    rim: u32,
    tray: u32,
    empty: u32,
    text: u32,
    muted: u32,
    accent: u32,
    on_accent: u32,
}

impl Theme {
    fn palette(self) -> Palette {
        match self {
            Theme::Light => Palette {
                background: rgb(249, 246, 240),
                surface: rgb(255, 252, 247),
                rim: rgb(224, 214, 225),
                tray: rgb(229, 218, 227),
                empty: rgb(216, 203, 217),
                text: rgb(37, 26, 42),
                muted: rgb(99, 76, 102),
                accent: rgb(96, 49, 142),
                on_accent: rgb(255, 248, 255),
            },
            Theme::Dark => Palette {
                background: rgb(27, 21, 33),
                surface: rgb(40, 31, 47),
                rim: rgb(78, 60, 86),
                tray: rgb(55, 42, 63),
                empty: rgb(72, 54, 80),
                text: rgb(251, 239, 251),
                muted: rgb(203, 185, 204),
                accent: rgb(224, 187, 255),
                on_accent: rgb(50, 25, 68),
            },
        }
    }
}

pub struct Layout {
    width: i32,
    height: i32,
    board: Rect,
    header: Rect,
    back: Rect,
}

impl Layout {
    pub fn new(width: i32, height: i32) -> Self {
        let s = |units: i32| ((width * units + 360) / 720).max(1);
        let header = Rect::new(0, 0, width, s(76));
        Self {
            width,
            height,
            board: Self::game_board(width, height, 0),
            header,
            back: Rect::new(0, header.y, s(100), header.h),
        }
    }

    fn game_board(width: i32, height: i32, menu_height: i32) -> Rect {
        let s = |units: i32| ((width * units + 360) / 720).max(1);
        let available = height - menu_height;
        let side = (width - s(60)).min(available - s(160)) / 4 * 4;
        let top = menu_height + (available - side - s(140)) / 2;
        Rect::new((width - side) / 2, top + s(88), side, side)
    }

    fn s(&self, units: i32) -> i32 {
        ((self.width * units + 360) / 720).max(1)
    }

    fn top_menu_items(&self) -> [(Rect, Action, &'static [u8]); 2] {
        let w = self.s(132);
        let h = self.s(108);
        [
            (Rect::new(0, 0, w, h), Action::Show(Page::About), b"About"),
            (
                Rect::new(self.width - w, 0, w, h),
                Action::Show(Page::Settings),
                b"Settings",
            ),
        ]
    }

    fn side_menu_button(&self) -> Rect {
        Rect::new(0, self.height - self.s(62), self.s(102), self.s(62))
    }

    fn sidebar(&self) -> Rect {
        Rect::new(0, 0, self.s(296), self.height)
    }

    fn side_menu_items(&self) -> [(Rect, Action, &'static [u8]); 2] {
        let w = self.sidebar().w;
        let row = self.s(84);
        let top = self.s(18);
        [
            (Rect::new(0, top, w, row), Action::Restart, b"New game"),
            (
                Rect::new(0, top + row, w, row),
                Action::Show(Page::Scores),
                b"Scores",
            ),
        ]
    }

    fn settings_controls(&self) -> [Rect; 3] {
        let x = self.board.x;
        let width = self.board.w;
        let gap = self.s(12);
        let top = self.header.bottom() + self.s(124);
        let half = (width - gap) / 2;
        let height = self.s(68);
        [
            Rect::new(x, top, half, height),
            Rect::new(x + half + gap, top, half, height),
            Rect::new(x, top + self.s(166), width, self.s(92)),
        ]
    }

    pub fn gesture(&self, app: &App, start: (i32, i32), end: (i32, i32)) -> Option<Action> {
        let (dx, dy) = (end.0 - start.0, end.1 - start.1);
        let threshold = self.s(25);
        if app.page == Page::Game
            && app.menu != Some(Menu::Top)
            && start.1 < self.s(24)
            && dy >= threshold
            && dy > dx.abs()
        {
            return Some(Action::OpenMenu(Menu::Top));
        }
        if (app.menu == Some(Menu::Top) && dy <= -threshold && -dy > dx.abs())
            || (app.menu == Some(Menu::Side) && dx <= -threshold && -dx > dy.abs())
        {
            return Some(Action::Dismiss);
        }
        if dx.abs().max(dy.abs()) >= threshold {
            if app.page != Page::Game || app.menu.is_some() || !self.board.contains(start) {
                return None;
            }
            return Some(Action::Move(if dx.abs() >= dy.abs() {
                if dx < 0 {
                    Direction::Left
                } else {
                    Direction::Right
                }
            } else if dy < 0 {
                Direction::Up
            } else {
                Direction::Down
            }));
        }
        let tapped = |rect: Rect| rect.contains(start) && rect.contains(end);
        if app.page != Page::Game {
            if tapped(self.back) {
                return Some(Action::Show(Page::Game));
            }
            if app.page == Page::Settings {
                let [light, dark, motion] = self.settings_controls();
                for (rect, action) in [
                    (light, Action::Theme(Theme::Light)),
                    (dark, Action::Theme(Theme::Dark)),
                    (motion, Action::ToggleMotion),
                ] {
                    if tapped(rect) {
                        return Some(action);
                    }
                }
            }
            return None;
        }
        let items = match app.menu {
            Some(Menu::Top) => self.top_menu_items(),
            Some(Menu::Side) => self.side_menu_items(),
            None => return tapped(self.side_menu_button()).then_some(Action::OpenMenu(Menu::Side)),
        };
        for (slot, action, _) in items {
            if tapped(slot) {
                return Some(action);
            }
        }
        let dismiss = match app.menu {
            Some(Menu::Top) => start.1 >= self.s(108) && end.1 >= self.s(108),
            Some(Menu::Side) => {
                tapped(self.side_menu_button())
                    || (!self.sidebar().contains(start) && !self.sidebar().contains(end))
            }
            None => false,
        };
        dismiss.then_some(Action::Dismiss)
    }

    fn tile(&self, board: Rect, index: usize) -> Rect {
        let gap = self.s(8);
        let size = (board.w - 5 * gap) / 4;
        let edge = (board.w - 4 * size - 3 * gap) / 2;
        Rect::new(
            board.x + edge + (index as i32 % 4) * (size + gap),
            board.y + edge + (index as i32 / 4) * (size + gap),
            size,
            size,
        )
    }

    pub fn draw(&self, cv: &mut Canvas<'_>, app: &App, now: u32) {
        let p = app.preferences.theme.palette();
        box_fill(
            cv,
            Rect::new(0, 0, self.width, self.height),
            0,
            p.background,
        );
        let title: &[u8] = match app.page {
            Page::Game => {
                self.draw_board(cv, app, now, &p);
                match app.menu {
                    Some(Menu::Top) => self.draw_top_menu(cv),
                    Some(Menu::Side) => self.draw_sidebar(cv, &p),
                    None => self.draw_side_menu_button(cv, p.text, false),
                }
                return;
            }
            Page::Settings => {
                self.draw_settings(cv, app, &p);
                b"Settings"
            }
            Page::About => {
                self.draw_about(cv, &p);
                b"About"
            }
            Page::Scores => {
                self.draw_scores(cv, app, &p);
                b"Scores"
            }
        };
        self.draw_header(cv, title, &p);
    }

    fn draw_header(&self, cv: &mut Canvas<'_>, title: &[u8], p: &Palette) {
        let header = self.header;
        box_fill(cv, header, 0, p.surface);
        box_fill(
            cv,
            Rect::new(0, header.bottom() - self.s(1), self.width, self.s(1)),
            0,
            p.rim,
        );
        let y = header.center().1;
        Icon::Back.draw(cv, (self.s(40), y), p.text);
        Font::Bold.draw(cv, (self.s(89), y), title, self.s(29), p.text);
    }

    fn menu_offset(&self, app: &App) -> i32 {
        if app.menu == Some(Menu::Top) {
            self.s(108)
        } else {
            0
        }
    }

    fn draw_top_menu(&self, cv: &mut Canvas<'_>) {
        let height = self.s(108);
        let surface = rgb(18, 18, 18);
        let ink = rgb(246, 246, 246);
        box_fill(cv, Rect::new(0, 0, self.width, height), 0, surface);
        box_fill(
            cv,
            Rect::new(0, height - self.s(1), self.width, self.s(1)),
            0,
            rgb(55, 55, 55),
        );
        for (rect, action, title) in self.top_menu_items() {
            let (x, _) = rect.center();
            self.draw_menu_icon(cv, (x, self.s(38)), action, ink);
            Font::Medium.center(cv, (x, self.s(80)), title, self.s(22), ink);
        }
    }

    fn draw_sidebar(&self, cv: &mut Canvas<'_>, p: &Palette) {
        let panel = self.sidebar();
        // Dim the covered game while leaving its state visible beside the panel.
        for row in cv.px.chunks_exact_mut(cv.stride).take(cv.h) {
            for pixel in &mut row[panel.w as usize..cv.w] {
                *pixel = 0xff00_0000 | ((*pixel & 0x00fe_fefe) >> 1);
            }
        }
        box_fill(cv, panel, 0, p.surface);
        for (rect, action, title) in self.side_menu_items() {
            let (_, y) = rect.center();
            self.draw_menu_icon(cv, (self.s(47), y), action, p.text);
            Font::Bold.draw(cv, (self.s(84), y), title, self.s(27), p.text);
            box_fill(
                cv,
                Rect::new(
                    self.s(24),
                    rect.bottom() - self.s(1),
                    panel.w - self.s(48),
                    self.s(1),
                ),
                0,
                p.rim,
            );
        }
        self.draw_side_menu_button(cv, p.text, true);
    }

    fn draw_side_menu_button(&self, cv: &mut Canvas<'_>, ink: u32, open: bool) {
        let (_, y) = self.side_menu_button().center();
        let icon = if open { Icon::Back } else { Icon::Menu };
        icon.draw(cv, (self.s(34), y), ink);
    }

    fn draw_menu_icon(&self, cv: &mut Canvas<'_>, center: (i32, i32), action: Action, ink: u32) {
        let icon = match action {
            Action::Restart => Icon::NewGame,
            Action::Show(Page::Scores) => Icon::Scores,
            Action::Show(Page::About) => Icon::About,
            Action::Show(Page::Settings) => Icon::Settings,
            _ => return,
        };
        icon.draw(cv, center, ink);
    }

    fn draw_board(&self, cv: &mut Canvas<'_>, app: &App, now: u32, p: &Palette) {
        let game = &app.game;
        let board = Self::game_board(self.width, self.height, self.menu_offset(app));
        let mut digits = [0; 20];
        let score = decimal(game.score(), &mut digits);
        let score_size = self
            .s(42)
            .min((board.w - self.s(140)) * 48 / Font::Bold.width(score, 48).max(1));
        Font::Medium.draw(
            cv,
            (board.x, board.y - self.s(58)),
            b"Score",
            self.s(21),
            p.muted,
        );
        Font::Bold.draw(
            cv,
            (board.x, board.y - self.s(27)),
            score,
            score_size,
            p.text,
        );
        let goal = Rect::new(
            board.right() - self.s(123),
            board.y - self.s(76),
            self.s(123),
            self.s(57),
        );
        box_fill(cv, goal, self.s(12), p.surface);
        let (goal_x, goal_y) = goal.center();
        Font::Medium.center(
            cv,
            (goal_x, goal_y - self.s(12)),
            if game.reached_goal() {
                b"Reached"
            } else {
                b"Goal"
            },
            self.s(16),
            p.muted,
        );
        Font::Bold.center(
            cv,
            (goal_x, goal_y + self.s(9)),
            b"2048",
            self.s(24),
            p.accent,
        );

        box_fill(cv, board, self.s(19), p.tray);
        for index in 0..16 {
            self.draw_tile(cv, self.tile(board, index), 0, p);
        }
        if let Some((elapsed, slide)) = app.animation(now).filter(|(time, _)| *time < MOVE_MS) {
            let remaining = (MOVE_MS - elapsed) as i32;
            let eased = 1000 - 1000 * remaining * remaining / (MOVE_MS * MOVE_MS) as i32;
            for (index, &value) in slide
                .before
                .iter()
                .enumerate()
                .filter(|(_, value)| **value != 0)
            {
                let from = self.tile(board, index);
                let to = self.tile(board, slide.destinations[index]);
                let rect = Rect {
                    x: from.x + (to.x - from.x) * eased / 1000,
                    y: from.y + (to.y - from.y) * eased / 1000,
                    ..from
                };
                self.draw_tile(cv, rect, value, p);
            }
        } else {
            for (index, &value) in game
                .cells()
                .iter()
                .enumerate()
                .filter(|(_, value)| **value != 0)
            {
                let mut tile = self.tile(board, index);
                if let Some((elapsed, slide)) = app.animation(now) {
                    let time = elapsed.saturating_sub(MOVE_MS) as i32;
                    let inset = if index == slide.spawned {
                        tile.w * (REVEAL_MS as i32 - time) / (4 * REVEAL_MS as i32)
                    } else if slide.merged & (1 << index) != 0 {
                        -(self.s(3) * (REVEAL_MS as i32 - time) / REVEAL_MS as i32)
                    } else {
                        0
                    };
                    tile = tile.inset(inset);
                }
                self.draw_tile(cv, tile, value, p);
            }
        }

        let status: &[u8] = if game.is_blocked() {
            b"No moves left"
        } else if game.reached_goal() {
            b"2048 reached"
        } else {
            b"Swipe to move"
        };
        Font::Bold.center(
            cv,
            (self.width / 2, board.bottom() + self.s(32)),
            status,
            self.s(23),
            p.text,
        );
    }

    fn draw_scores(&self, cv: &mut Canvas<'_>, app: &App, p: &Palette) {
        let x = self.board.x + self.s(24);
        let mut top = self.header.bottom() + self.s(36);
        for (label, score, color) in [
            (b"Current score".as_slice(), app.game.score(), p.text),
            (b"Best score", app.preferences.best_score, p.accent),
        ] {
            let card = Rect::new(self.board.x, top, self.board.w, self.s(124));
            box_fill(cv, card, self.s(15), p.surface);
            Font::Medium.draw(cv, (x, top + self.s(32)), label, self.s(22), p.muted);
            let mut digits = [0; 20];
            let score = decimal(score, &mut digits);
            let size = self
                .s(48)
                .min((card.w - self.s(48)) * 48 / Font::Bold.width(score, 48).max(1));
            Font::Bold.draw(cv, (x, top + self.s(81)), score, size, color);
            top = card.bottom() + self.s(16);
        }
    }

    fn draw_tile(&self, cv: &mut Canvas<'_>, rect: Rect, value: u32, p: &Palette) {
        let (fill, ink) = match value {
            0 => (p.empty, p.text),
            2 => (rgb(250, 239, 225), rgb(55, 35, 40)),
            4 => (rgb(241, 222, 243), rgb(64, 32, 75)),
            8 => (rgb(224, 195, 234), rgb(61, 29, 73)),
            16 => (rgb(203, 161, 225), rgb(52, 23, 69)),
            32 => (rgb(177, 123, 212), rgb(35, 13, 57)),
            64 => (rgb(129, 70, 168), rgb(255, 247, 255)),
            128 => (rgb(249, 209, 175), rgb(73, 34, 30)),
            256 => (rgb(240, 171, 126), rgb(65, 27, 21)),
            512 => (rgb(225, 133, 95), rgb(52, 22, 23)),
            1024 => (rgb(160, 62, 86), rgb(255, 246, 243)),
            _ => (rgb(82, 38, 133), rgb(255, 243, 181)),
        };
        box_fill(cv, rect, self.s(11), fill);
        if value == 0 {
            return;
        }
        let mut digits = [0; 20];
        let number = decimal(u64::from(value), &mut digits);
        let size = (rect.w * 57 / 100)
            .min((rect.w - self.s(12)) * 48 / Font::Bold.width(number, 48).max(1));
        Font::Bold.center(cv, rect.center(), number, size, ink);
    }

    fn draw_settings(&self, cv: &mut Canvas<'_>, app: &App, p: &Palette) {
        let [light, dark, motion] = self.settings_controls();
        Font::Bold.draw(
            cv,
            (light.x, self.header.bottom() + self.s(62)),
            b"Appearance",
            self.s(34),
            p.text,
        );
        for (rect, name, theme) in [
            (light, b"Light".as_slice(), Theme::Light),
            (dark, b"Dark", Theme::Dark),
        ] {
            let selected = app.preferences.theme == theme;
            box_fill(
                cv,
                rect,
                self.s(12),
                if selected { p.accent } else { p.rim },
            );
            if !selected {
                box_fill(cv, rect.inset(self.s(2)), self.s(10), p.surface);
            }
            Font::Bold.center(
                cv,
                rect.center(),
                name,
                self.s(26),
                if selected { p.on_accent } else { p.text },
            );
        }
        Font::Bold.draw(
            cv,
            (motion.x, motion.y - self.s(40)),
            b"Animation",
            self.s(34),
            p.text,
        );
        box_fill(cv, motion, self.s(12), p.surface);
        Font::Bold.draw(
            cv,
            (motion.x + self.s(16), motion.y + self.s(26)),
            b"Reduce motion",
            self.s(25),
            p.text,
        );
        Font::Medium.draw(
            cv,
            (motion.x + self.s(16), motion.y + self.s(59)),
            b"Show moves instantly",
            self.s(20),
            p.muted,
        );
        let switch = Rect::new(
            motion.right() - self.s(91),
            motion.center().1 - self.s(16),
            self.s(72),
            self.s(32),
        );
        let on = app.preferences.reduce_motion;
        box_fill(cv, switch, switch.h / 2, if on { p.accent } else { p.rim });
        let knob = switch.h - self.s(8);
        let x = if on {
            switch.right() - knob - self.s(4)
        } else {
            switch.x + self.s(4)
        };
        box_fill(
            cv,
            Rect::new(x, switch.y + self.s(4), knob, knob),
            knob / 2,
            if on { p.on_accent } else { p.text },
        );
        if app.save_failed {
            Font::Medium.draw(
                cv,
                (motion.x, motion.bottom() + self.s(37)),
                b"Could not save your preferences.",
                self.s(20),
                p.text,
            );
        }
    }

    fn draw_about(&self, cv: &mut Canvas<'_>, p: &Palette) {
        let center = self.width / 2;
        let top = self.header.bottom();
        let size = self.s(130);
        mark(
            cv,
            Rect::new(center - size / 2, top + self.s(42), size, size),
            false,
        );
        Font::Bold.center(
            cv,
            (center, top + self.s(211)),
            b"Tile Foundry",
            self.s(42),
            p.text,
        );
        let credit = b"by BlackCurrant";
        let credit_size = self.s(22);
        let credit_x = center - (Font::Bold.width(credit, credit_size) + self.s(37)) / 2;
        mark(
            cv,
            Rect::new(credit_x, top + self.s(246), self.s(29), self.s(29)),
            true,
        );
        Font::Bold.draw(
            cv,
            (credit_x + self.s(37), top + self.s(261)),
            credit,
            credit_size,
            p.accent,
        );
        Font::Medium.center(
            cv,
            (center, top + self.s(306)),
            VERSION.as_bytes(),
            self.s(20),
            p.muted,
        );
        let (left, y) = (self.board.x, top + self.s(389));
        box_fill(
            cv,
            Rect::new(left, y - self.s(32), self.board.w, self.s(1)),
            0,
            p.rim,
        );
        Font::Bold.draw(cv, (left, y), b"How to play", self.s(29), p.text);
        for (row, copy) in [
            b"Swipe to slide the tiles.".as_slice(),
            b"Matching tiles merge into one.",
            b"Make 2048 and keep playing.",
        ]
        .into_iter()
        .enumerate()
        {
            Font::Medium.draw(
                cv,
                (left, y + self.s(41 + 32 * row as i32)),
                copy,
                self.s(22),
                p.muted,
            );
        }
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

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use crate::app::Preferences;

    #[test]
    fn all_handset_surfaces_support_both_themes_and_menu_actions() {
        for (w, h) in [
            (540, 960),
            (720, 720),
            (720, 1280),
            (768, 1280),
            (1440, 1440),
        ] {
            let layout = Layout::new(w, h);
            let mut app = App::new(1, Preferences::default());
            for rect in [layout.board, layout.settings_controls()[2]] {
                assert!(rect.x >= 0 && rect.right() <= w && rect.y >= 0 && rect.bottom() <= h);
            }
            let (x, y) = layout.board.center();
            for (dx, dy, direction) in [
                (-100, 8, Direction::Left),
                (85, -8, Direction::Right),
                (8, -85, Direction::Up),
                (-8, 100, Direction::Down),
            ] {
                assert_eq!(
                    layout.gesture(&app, (x, y), (x + dx, y + dy)),
                    Some(Action::Move(direction))
                );
            }
            assert_eq!(
                layout.gesture(&app, (x, 0), (x, 110)),
                Some(Action::OpenMenu(Menu::Top))
            );
            let top_items = layout.top_menu_items();
            let [restart, scores] = layout.side_menu_items();
            for (slot, _, _) in top_items.into_iter().chain([restart, scores]) {
                let center = slot.center();
                assert_eq!(layout.gesture(&app, center, center), None);
            }
            assert_eq!(layout.menu_offset(&app), 0);
            app.dispatch(Action::OpenMenu(Menu::Top), 0);
            assert_eq!(layout.menu_offset(&app), top_items[0].0.h);
            let open_board = Layout::game_board(w, h, layout.menu_offset(&app));
            assert!(open_board.y - layout.s(76) >= layout.menu_offset(&app));
            assert!(open_board.bottom() + layout.s(48) <= h);
            assert_eq!(
                layout.gesture(&app, (x, 110), (x, 0)),
                Some(Action::Dismiss)
            );
            assert_eq!(layout.gesture(&app, (x, y), (x, y)), Some(Action::Dismiss));
            let blank = (w / 2, top_items[0].0.h / 2);
            assert_eq!(layout.gesture(&app, blank, blank), None);
            for (slot, expected, _) in top_items {
                let center = slot.center();
                assert_eq!(layout.gesture(&app, center, center), Some(expected));
            }
            assert_eq!(
                layout.gesture(&app, restart.0.center(), restart.0.center()),
                None
            );
            assert_eq!(
                layout.gesture(&app, scores.0.center(), scores.0.center()),
                Some(Action::Dismiss)
            );
            app.dispatch(Action::Dismiss, 0);
            let button = layout.side_menu_button().center();
            let open_side = layout.gesture(&app, button, button);
            assert_eq!(open_side, Some(Action::OpenMenu(Menu::Side)));
            app.dispatch(open_side.unwrap(), 0);
            assert_eq!(layout.menu_offset(&app), 0);
            assert_eq!(restart.0.x, 0);
            assert_eq!(scores.0.x, 0);
            assert_eq!(restart.0.bottom(), scores.0.y);
            assert!(scores.0.right() < w / 2);
            for (slot, expected, _) in [restart, scores] {
                let center = slot.center();
                assert_eq!(layout.gesture(&app, center, center), Some(expected));
            }
            assert_eq!(layout.gesture(&app, button, button), Some(Action::Dismiss));
            assert_eq!(layout.gesture(&app, (x, y), (x, y)), Some(Action::Dismiss));
            assert_eq!(
                layout.gesture(&app, (x, y), (x - 100, y)),
                Some(Action::Dismiss)
            );
            app.dispatch(Action::Show(Page::Scores), 0);
            let back = layout.back.center();
            assert_eq!(
                layout.gesture(&app, back, back),
                Some(Action::Show(Page::Game))
            );
            app.dispatch(Action::Show(Page::Settings), 0);
            let theme = layout.settings_controls()[1].center();
            assert_eq!(
                layout.gesture(&app, theme, theme),
                Some(Action::Theme(Theme::Dark))
            );
            let back = layout.back.center();
            assert_eq!(
                layout.gesture(&app, back, back),
                Some(Action::Show(Page::Game))
            );
            let stride = w as usize + 8;
            let mut pixels = std::vec![0; stride * h as usize];
            let mut cv = Canvas {
                w: w as usize,
                h: h as usize,
                stride,
                px: &mut pixels,
            };
            for theme in [Theme::Light, Theme::Dark] {
                app.preferences.theme = theme;
                app.dispatch(Action::Show(Page::Game), 0);
                app.dispatch(Action::OpenMenu(Menu::Side), 0);
                layout.draw(&mut cv, &app, 0);
                assert_eq!(cv.px[0], theme.palette().surface);
                assert_ne!(cv.px[w as usize - 1], theme.palette().background);
                assert_eq!(cv.px[w as usize - 1] >> 24, 255);
                // The New game glyph includes partial coverage over the drawer surface.
                let center = layout.side_menu_items()[0].0.center().1 as usize;
                let glyph_row = &cv.px[center * stride..][..layout.s(68) as usize];
                let palette = theme.palette();
                assert!(glyph_row
                    .iter()
                    .any(|&pixel| pixel != palette.text && pixel != palette.surface));
                app.dispatch(Action::Dismiss, 0);
                for page in [Page::Game, Page::Settings, Page::About, Page::Scores] {
                    app.page = page;
                    layout.draw(&mut cv, &app, 0);
                    assert!(cv.px.contains(&theme.palette().accent));
                    let palette = theme.palette();
                    assert_eq!(
                        cv.px[0],
                        if page == Page::Game {
                            palette.background
                        } else {
                            palette.surface
                        }
                    );
                }
            }
            assert!(cv
                .px
                .chunks_exact(stride)
                .all(|row| row[w as usize..].iter().all(|value| *value == 0)));
        }
    }
}
