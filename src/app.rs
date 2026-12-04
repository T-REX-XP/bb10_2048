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
}

impl Preferences {
    pub fn decode(bytes: &[u8]) -> Self {
        match bytes {
            [b'T', b'F', 1, theme @ 0..=1, motion @ 0..=1] => Self {
                theme: if *theme == 0 {
                    Theme::Light
                } else {
                    Theme::Dark
                },
                reduce_motion: *motion != 0,
            },
            _ => Self::default(),
        }
    }

    pub fn encode(self) -> [u8; 5] {
        [
            b'T',
            b'F',
            1,
            u8::from(self.theme == Theme::Dark),
            u8::from(self.reduce_motion),
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Game,
    Settings,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Move(Direction),
    Restart,
    OpenMenu,
    Dismiss,
    Show(Page),
    Theme(Theme),
    ToggleMotion,
}

pub struct App {
    pub game: Game,
    pub preferences: Preferences,
    pub page: Page,
    pub menu: bool,
    pub save_failed: bool,
    animation: Option<(u32, Slide)>,
}

impl App {
    pub fn new(seed: u64, preferences: Preferences) -> Self {
        Self {
            game: Game::new(seed),
            preferences,
            page: Page::Game,
            menu: false,
            save_failed: false,
            animation: None,
        }
    }

    pub fn dispatch(&mut self, action: Action, now: u32) {
        match action {
            Action::Move(direction) => {
                if let Some(slide) = self.game.slide_with_motion(direction) {
                    self.animation = (!self.preferences.reduce_motion).then_some((now, slide));
                }
            }
            Action::Restart => {
                self.animation = None;
                self.game.restart();
            }
            Action::OpenMenu => {
                if self.page == Page::Game {
                    self.animation = None;
                    self.menu = true;
                }
            }
            Action::Dismiss => self.menu = false,
            Action::Show(page) => {
                self.page = page;
                self.menu = false;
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
    }

    #[test]
    fn navigation_keeps_board_and_preferences_disable_motion() {
        let mut app = App::new(1, Preferences::default());
        app.dispatch(Action::Move(Direction::Right), 10);
        assert!(app.animation(10).is_some());
        assert!(app.animation(10 + MOVE_MS + REVEAL_MS).is_none());
        let cells = *app.game.cells();
        app.dispatch(Action::OpenMenu, 20);
        app.dispatch(Action::OpenMenu, 21);
        assert!(app.menu);
        app.dispatch(Action::Show(Page::Settings), 30);
        app.dispatch(Action::Theme(Theme::Dark), 30);
        app.dispatch(Action::ToggleMotion, 30);
        app.dispatch(Action::Show(Page::Game), 40);
        assert_eq!(app.game.cells(), &cells);
        app.dispatch(Action::Move(Direction::Left), 50);
        assert!(app.animation(50).is_none());
    }
}
