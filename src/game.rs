const SIDE: usize = 4;
const CELLS: usize = SIDE * SIDE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn index(self, lane: usize, depth: usize) -> usize {
        match self {
            Self::Left => lane * SIDE + depth,
            Self::Right => lane * SIDE + SIDE - 1 - depth,
            Self::Up => depth * SIDE + lane,
            Self::Down => (SIDE - 1 - depth) * SIDE + lane,
        }
    }
}

pub struct Game {
    cells: [u32; CELLS],
    score: u64,
    reached_goal: bool,
    random: u64,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut game = Self {
            cells: [0; CELLS],
            score: 0,
            reached_goal: false,
            random: seed,
        };
        game.restart();
        game
    }

    pub fn restart(&mut self) {
        self.cells = [0; CELLS];
        self.score = 0;
        self.reached_goal = false;
        self.spawn();
        self.spawn();
    }

    pub fn cells(&self) -> &[u32; CELLS] {
        &self.cells
    }

    pub fn score(&self) -> u64 {
        self.score
    }

    pub fn reached_goal(&self) -> bool {
        self.reached_goal
    }

    pub fn is_blocked(&self) -> bool {
        self.cells.iter().enumerate().all(|(index, &tile)| {
            tile != 0
                && (index % SIDE == SIDE - 1 || tile != self.cells[index + 1])
                && (index / SIDE == SIDE - 1 || tile != self.cells[index + SIDE])
        })
    }

    pub fn slide(&mut self, direction: Direction) -> bool {
        let previous = self.cells;
        for lane in 0..SIDE {
            let line = core::array::from_fn(|depth| previous[direction.index(lane, depth)]);
            let (merged, points) = collapse(line);
            self.score += points;
            self.reached_goal |= merged.contains(&2048);
            for (depth, tile) in merged.into_iter().enumerate() {
                self.cells[direction.index(lane, depth)] = tile;
            }
        }
        if self.cells == previous {
            return false;
        }
        self.spawn();
        true
    }

    fn spawn(&mut self) {
        let empty_count = self.cells.iter().filter(|&&tile| tile == 0).count();
        let slot = self.sample(empty_count as u32) as usize;
        let tile = if self.sample(10) == 0 { 4 } else { 2 };
        for cell in self
            .cells
            .iter_mut()
            .filter(|cell| **cell == 0)
            .skip(slot)
            .take(1)
        {
            *cell = tile;
        }
    }

    fn sample(&mut self, bound: u32) -> u32 {
        // SplitMix64 produces a full-period sequence even with an initial seed of zero.
        // Reject the short remainder at the bottom of the range to avoid modulo bias.
        let threshold = bound.wrapping_neg() % bound;
        loop {
            self.random = self.random.wrapping_add(0x9e3779b97f4a7c15);
            let mut mixed = self.random;
            mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d049bb133111eb);
            let value = ((mixed ^ (mixed >> 31)) >> 32) as u32;
            if value >= threshold {
                return value % bound;
            }
        }
    }
}

fn collapse(line: [u32; SIDE]) -> ([u32; SIDE], u64) {
    let mut tiles = line.into_iter().filter(|tile| *tile != 0).peekable();
    let mut result = [0; SIDE];
    let mut points = 0;

    for cell in &mut result {
        let Some(tile) = tiles.next() else { break };
        *cell = tile;
        if tiles.peek() == Some(&tile) {
            tiles.next();
            *cell = tile * 2;
            points += u64::from(*cell);
        }
    }
    (result, points)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_with(cells: [u32; CELLS]) -> Game {
        Game {
            cells,
            ..Game::new(1)
        }
    }

    #[test]
    fn merges_each_original_tile_at_most_once() {
        assert_eq!(collapse([2, 2, 2, 2]), ([4, 4, 0, 0], 8));
        assert_eq!(collapse([2, 0, 2, 4]), ([4, 4, 0, 0], 4));
        assert_eq!(collapse([2, 2, 2, 0]), ([4, 2, 0, 0], 4));
    }

    #[test]
    fn moves_in_every_direction_and_spawns_once() {
        for (direction, destination) in [
            (Direction::Left, 4),
            (Direction::Right, 7),
            (Direction::Up, 1),
            (Direction::Down, 13),
        ] {
            let mut game = game_with([0; CELLS]);
            game.cells[5] = 8;
            assert!(game.slide(direction));
            assert_eq!(game.cells[destination], 8);
            assert_eq!(game.cells.iter().filter(|&&tile| tile != 0).count(), 2);
            assert_eq!(game.score(), 0);
        }
    }

    #[test]
    fn no_op_preserves_board_score_and_random_sequence() {
        let mut game = game_with([0; CELLS]);
        game.cells[0] = 2;
        let previous = game.cells;
        let random = game.random;
        assert!(!game.slide(Direction::Left));
        assert_eq!(game.cells, previous);
        assert_eq!(game.score(), 0);
        assert_eq!(game.random, random);
    }

    #[test]
    fn milestone_allows_continued_play_and_restart() {
        let mut game = game_with([0; CELLS]);
        game.cells[..2].copy_from_slice(&[1024, 1024]);
        assert!(game.slide(Direction::Left));
        assert!(game.reached_goal());
        assert_eq!(game.score(), 2048);
        assert!(game.slide(Direction::Right));
        assert!(game.reached_goal());
        game.restart();
        assert_eq!(game.score(), 0);
        assert!(!game.reached_goal());
        assert_eq!(game.cells.iter().filter(|&&tile| tile != 0).count(), 2);
        assert!(game.cells.iter().all(|&tile| matches!(tile, 0 | 2 | 4)));
    }

    #[test]
    fn detects_a_full_board_with_no_adjacent_pair() {
        let mut game = game_with([2, 4, 2, 4, 4, 2, 4, 2, 2, 4, 2, 4, 4, 2, 4, 2]);
        assert!(game.is_blocked());
        game.cells[4] = 2;
        assert!(!game.is_blocked());
    }
}
