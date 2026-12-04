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

pub struct Slide {
    pub before: [u32; CELLS],
    pub destinations: [usize; CELLS],
    pub merged: u16,
    pub spawned: usize,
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
        self.slide_with_motion(direction).is_some()
    }

    pub fn slide_with_motion(&mut self, direction: Direction) -> Option<Slide> {
        let previous = self.cells;
        let mut destinations = core::array::from_fn(|index| index);
        let mut merged_cells = 0;
        for lane in 0..SIDE {
            let indices = core::array::from_fn(|depth| direction.index(lane, depth));
            let line = indices.map(|index| previous[index]);
            let collapsed = collapse(line);
            self.score += collapsed.points;
            self.reached_goal |= collapsed.tiles.contains(&2048);
            for (depth, index) in indices.into_iter().enumerate() {
                self.cells[index] = collapsed.tiles[depth];
                destinations[index] = indices[collapsed.destination[depth]];
                if collapsed.merged & (1 << depth) != 0 {
                    merged_cells |= 1 << index;
                }
            }
        }
        if self.cells == previous {
            return None;
        }
        Some(Slide {
            before: previous,
            destinations,
            merged: merged_cells,
            spawned: self.spawn(),
        })
    }

    fn spawn(&mut self) -> usize {
        let empty_count = self.cells.iter().filter(|&&tile| tile == 0).count();
        let slot = self.sample(empty_count as u32) as usize;
        let tile = if self.sample(10) == 0 { 4 } else { 2 };
        let (index, cell) = self
            .cells
            .iter_mut()
            .enumerate()
            .filter(|(_, cell)| **cell == 0)
            .nth(slot)
            .expect("a changed board has an empty cell");
        *cell = tile;
        index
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

struct CollapsedLine {
    tiles: [u32; SIDE],
    destination: [usize; SIDE],
    merged: u8,
    points: u64,
}

fn collapse(line: [u32; SIDE]) -> CollapsedLine {
    let mut tiles = line
        .into_iter()
        .enumerate()
        .filter(|(_, tile)| *tile != 0)
        .peekable();
    let mut result = CollapsedLine {
        tiles: [0; SIDE],
        destination: [0, 1, 2, 3],
        merged: 0,
        points: 0,
    };
    for (depth, cell) in result.tiles.iter_mut().enumerate() {
        let Some((source, tile)) = tiles.next() else {
            break;
        };
        *cell = tile;
        result.destination[source] = depth;
        if let Some((other, _)) = tiles.next_if(|&(_, next)| next == tile) {
            result.destination[other] = depth;
            *cell = tile * 2;
            result.merged |= 1 << depth;
            result.points += u64::from(*cell);
        }
    }
    result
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
        for (line, tiles, points) in [
            ([2, 2, 2, 2], [4, 4, 0, 0], 8),
            ([2, 0, 2, 4], [4, 4, 0, 0], 4),
            ([2, 2, 2, 0], [4, 2, 0, 0], 4),
        ] {
            let result = collapse(line);
            assert_eq!((result.tiles, result.points), (tiles, points));
        }
    }

    #[test]
    fn slide_tracks_both_merge_sources_and_distinct_spawn() {
        let mut game = game_with([2, 0, 2, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let motion = game.slide_with_motion(Direction::Right).unwrap();
        assert_eq!(&motion.destinations[..4], &[2, 1, 2, 3]);
        assert_eq!(motion.merged, 1 << 2);
        assert_ne!(motion.spawned, 2);
        assert_ne!(motion.spawned, 3);
        assert!(matches!(game.cells()[motion.spawned], 2 | 4));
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
