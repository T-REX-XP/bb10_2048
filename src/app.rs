use crate::game::{Direction, Game, Slide};

pub const VERSION: &str = match option_env!("BB10_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};
pub const MOVE_MS: u32 = 125;
pub const REVEAL_MS: u32 = 85;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub theme: Theme,
    pub reduce_motion: bool,
    pub best_score: u64,
}

impl Preferences {
    pub const ENCODED_LEN: usize = 13;

    pub fn decode(bytes: &[u8]) -> Self {
        let (theme, motion, best_score) = match bytes {
            [b'T', b'F', 1, theme @ 0..=1, motion @ 0..=1] => (*theme, *motion, 0),
            [b'T', b'F', 2, theme @ 0..=1, motion @ 0..=1, score @ ..] => {
                let Ok(score) = score.try_into() else {
                    return Self::default();
                };
                (*theme, *motion, u64::from_le_bytes(score))
            }
            _ => return Self::default(),
        };
        Self {
            theme: if theme == 0 {
                Theme::Light
            } else {
                Theme::Dark
            },
            reduce_motion: motion != 0,
            best_score,
        }
    }

    pub fn encode(self) -> [u8; Self::ENCODED_LEN] {
        let mut bytes = [0; Self::ENCODED_LEN];
        bytes[..5].copy_from_slice(&[
            b'T',
            b'F',
            2,
            u8::from(self.theme == Theme::Dark),
            u8::from(self.reduce_motion),
        ]);
        bytes[5..].copy_from_slice(&self.best_score.to_le_bytes());
        bytes
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Game,
    Settings,
    About,
    Scores,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Top,
    Side,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Move(Direction),
    Restart,
    OpenMenu(Menu),
    Dismiss,
    Show(Page),
    Theme(Theme),
    ToggleMotion,
}

pub struct App {
    pub game: Game,
    pub preferences: Preferences,
    pub page: Page,
    pub menu: Option<Menu>,
    pub save_failed: bool,
    animation: Option<(u32, Slide)>,
}

impl App {
    pub fn new(seed: u64, preferences: Preferences) -> Self {
        Self {
            game: Game::new(seed),
            preferences,
            page: Page::Game,
            menu: None,
            save_failed: false,
            animation: None,
        }
    }

    pub fn dispatch(&mut self, action: Action, now: u32) {
        match action {
            Action::Move(direction) => {
                if let Some(slide) = self.game.slide_with_motion(direction) {
                    self.preferences.best_score =
                        self.preferences.best_score.max(self.game.score());
                    self.animation = (!self.preferences.reduce_motion).then_some((now, slide));
                }
            }
            Action::Restart => {
                self.animation = None;
                self.menu = None;
                self.game.restart();
            }
            Action::OpenMenu(menu) => {
                if self.page == Page::Game {
                    self.animation = None;
                    self.menu = Some(menu);
                }
            }
            Action::Dismiss => self.menu = None,
            Action::Show(page) => {
                self.page = page;
                self.menu = None;
            }
            Action::Theme(theme) => self.preferences.theme = theme,
            Action::ToggleMotion => {
                self.preferences.reduce_motion = !self.preferences.reduce_motion;
                self.animation = None;
            }
        }
    }

    pub fn animation(&self, now: u32) -> Option<(u32, &Slide)> {
        let (start, slide) = self.animation.as_ref()?;
        let elapsed = now.wrapping_sub(*start);
        (elapsed < MOVE_MS + REVEAL_MS).then_some((elapsed, slide))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip_and_reject_bad_data() {
        for theme in [Theme::Light, Theme::Dark] {
            for reduce_motion in [false, true] {
                let expected = Preferences {
                    theme,
                    reduce_motion,
                    best_score: 78_234,
                };
                assert_eq!(Preferences::decode(&expected.encode()), expected);
            }
        }
        for bytes in [
            &b""[..],
            b"TF\x01\x02\x01",
            b"TF\x02\x00\x00",
            b"TF\x01\x01\x01extra",
        ] {
            assert_eq!(Preferences::decode(bytes), Preferences::default());
        }
        assert_eq!(
            Preferences::decode(b"TF\x01\x01\x01"),
            Preferences {
                theme: Theme::Dark,
                reduce_motion: true,
                best_score: 0,
            }
        );
    }

    #[test]
    fn navigation_keeps_board_and_preferences_disable_motion() {
        let mut app = App::new(1, Preferences::default());
        app.dispatch(Action::Move(Direction::Right), 10);
        assert!(app.animation(10).is_some());
        assert!(app.animation(10 + MOVE_MS + REVEAL_MS).is_none());
        let cells = *app.game.cells();
        app.dispatch(Action::OpenMenu(Menu::Top), 20);
        app.dispatch(Action::OpenMenu(Menu::Top), 21);
        assert_eq!(app.menu, Some(Menu::Top));
        app.dispatch(Action::Show(Page::Settings), 30);
        app.dispatch(Action::Theme(Theme::Dark), 30);
        app.dispatch(Action::ToggleMotion, 30);
        app.dispatch(Action::Show(Page::Game), 40);
        assert_eq!(app.game.cells(), &cells);
        app.dispatch(Action::Move(Direction::Left), 50);
        assert!(app.animation(50).is_none());
    }

    #[test]
    fn new_game_closes_menu_and_preserves_a_best_score() {
        let mut app = App::new(1, Preferences::default());
        for direction in [
            Direction::Left,
            Direction::Up,
            Direction::Right,
            Direction::Down,
        ]
        .into_iter()
        .cycle()
        .take(24)
        {
            app.dispatch(Action::Move(direction), 0);
        }
        let best = app.game.score();
        assert!(best > 0);
        assert_eq!(app.preferences.best_score, best);
        app.dispatch(Action::OpenMenu(Menu::Side), 0);
        app.dispatch(Action::Show(Page::Scores), 0);
        app.dispatch(Action::Show(Page::Game), 0);
        assert_eq!(app.game.score(), best);
        app.dispatch(Action::OpenMenu(Menu::Side), 0);
        app.dispatch(Action::Restart, 0);
        assert_eq!(app.menu, None);
        assert_eq!(app.game.score(), 0);
        assert_eq!(
            Preferences::decode(&app.preferences.encode()).best_score,
            best
        );
    }
}
