use std::collections::VecDeque;

use bevy::{
    ecs::{event::Event, resource::Resource},
    math::IVec2,
};

pub const PLAYFIELD_WIDTH: i32 = 10;
pub const PLAYFIELD_HEIGHT: i32 = 20;

#[derive(Clone, Copy)]
struct Tetromino {
    kind: TetrominoKind,
    blocks: [IVec2; 4],
}

#[derive(Clone, Copy)]
pub enum TetrominoKind {
    I,
    O,
    Z,
    S,
    T,
    L,
    J,
}

#[derive(Resource)]
pub struct GameState {
    playfield: Vec<Option<TetrominoKind>>,
    active_tetromino_kind: TetrominoKind,
    active_blocks: [IVec2; 4],
    active_pos: IVec2,
    active_rotation: usize,
    ghost_pos: IVec2,
    bag: VecDeque<Tetromino>,
    game_over: bool,
    score: u32,
}

pub enum ScoreKind {
    Single,
    Double,
    Triple,
    Tetris,
}

#[derive(Event)]
pub struct ScoreEvent {
    pub kind: ScoreKind,
    pub lines_cleared: Vec<usize>,
}

#[derive(Clone, Copy)]
pub enum GameCommand {
    MoveRight,
    MoveLeft,
    RotateRight,
    RotateLeft,
    SoftDrop,
    HardDrop,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            playfield: vec![None; (PLAYFIELD_WIDTH * PLAYFIELD_HEIGHT) as usize],
            active_tetromino_kind: TETROMINOS[0].kind,
            active_blocks: TETROMINOS[0].blocks,
            active_pos: IVec2::new(4, 21),
            active_rotation: 0,
            ghost_pos: IVec2::new(4, 0),
            bag: VecDeque::from(TETROMINOS),
            game_over: false,
            score: 0,
        }
    }

    pub fn execute(&mut self, cmd: GameCommand) -> Option<ScoreEvent> {
        let mut result = None;

        if self.game_over {
            return result;
        }

        use GameCommand::*;
        match cmd {
            MoveRight => self.move_sideways(1),
            MoveLeft => self.move_sideways(-1),
            RotateRight => self.rotate(1),
            RotateLeft => self.rotate(-1),
            SoftDrop => result = self.soft_place(),
            HardDrop => result = self.hard_place(),
        }

        self.update_ghost_pos();

        result
    }

    fn move_sideways(&mut self, direction: i32) {
        let pos = IVec2::new(self.active_pos.x + direction, self.active_pos.y);
        if self.is_valid(pos, &self.active_blocks) {
            self.active_pos = pos;
        }
    }

    fn rotate(&mut self, direction: i32) {
        let blocks = [
            self.active_blocks[0].perp() * -direction,
            self.active_blocks[1].perp() * -direction,
            self.active_blocks[2].perp() * -direction,
            self.active_blocks[3].perp() * -direction,
        ];

        let new_rotation = (self.active_rotation as i32 + direction).rem_euclid(4) as usize;
        let table = match self.active_tetromino_kind {
            TetrominoKind::I => &I_WALL_KICK_OFFSETS,
            TetrominoKind::O => return,
            _ => &WALL_KICK_OFFSETS,
        };

        for i in 0..5 {
            let a = table[self.active_rotation][i];
            let b = table[new_rotation][i];
            let offset = a - b;
            let pos = self.active_pos + offset;
            if self.is_valid(pos, &blocks) {
                self.active_blocks = blocks;
                self.active_pos = pos;
                self.active_rotation = new_rotation;
                break;
            }
        }
    }

    fn soft_place(&mut self) -> Option<ScoreEvent> {
        let pos = self.active_pos - IVec2::Y;
        if self.is_valid(pos, &self.active_blocks) {
            self.active_pos = pos;
            None
        } else {
            self.place_active()
        }
    }

    fn hard_place(&mut self) -> Option<ScoreEvent> {
        self.active_pos = self.ghost_pos;
        self.place_active()
    }

    fn place_active(&mut self) -> Option<ScoreEvent> {
        let mut result = None;
        let blocks = self.active_block_pos();

        // check if stack overflow
        if blocks.iter().any(|pos| pos.y >= PLAYFIELD_HEIGHT) {
            self.game_over = true;
            return result;
        }

        // place active blocks
        for pos in blocks {
            self.playfield[(pos.y * PLAYFIELD_WIDTH + pos.x) as usize] =
                Some(self.active_tetromino_kind);
        }

        let lines_cleared = self.clear_lines();

        if !lines_cleared.is_empty() {
            let kind = match lines_cleared.len() {
                1 => ScoreKind::Single,
                2 => ScoreKind::Double,
                3 => ScoreKind::Triple,
                4 => ScoreKind::Tetris,
                _ => unreachable!(),
            };

            self.score += kind.value();
            result = Some(ScoreEvent {
                kind,
                lines_cleared,
            });
        }

        // get next active
        let Some(tetromino) = self.bag.pop_front() else {
            return result;
        };

        self.active_tetromino_kind = tetromino.kind;
        self.active_blocks = tetromino.blocks;
        self.active_pos = IVec2::new(4, 21);
        self.active_rotation = 0;

        // refill bag
        if self.bag.len() < TETROMINOS.len() {
            self.bag.extend(TETROMINOS);
        }
        result
    }

    fn is_valid(&self, pos: IVec2, blocks: &[IVec2]) -> bool {
        blocks.iter().map(|b| pos + *b).all(|b| {
            b.x >= 0
                && b.x < PLAYFIELD_WIDTH
                && b.y >= 0
                && (b.y >= PLAYFIELD_HEIGHT
                    || self.playfield[(b.y * PLAYFIELD_WIDTH + b.x) as usize].is_none())
        })
    }

    fn clear_lines(&mut self) -> Vec<usize> {
        let h = PLAYFIELD_HEIGHT as usize;
        let w = PLAYFIELD_WIDTH as usize;

        let mut lines_cleared = Vec::new();

        let mut y = 0;
        while y < h {
            let i = y * w;

            let full_line = self.playfield[i..i + w].iter().all(|b| b.is_some());

            if full_line {
                lines_cleared.push(y + lines_cleared.len());
                self.playfield.copy_within(i + w.., i);
                self.playfield[(h - 1) * w..].fill(None);
            } else {
                y += 1;
            }
        }

        lines_cleared
    }

    fn update_ghost_pos(&mut self) {
        let mut pos = self.active_pos - IVec2::Y;
        while self.is_valid(pos, &self.active_blocks) {
            pos.y -= 1;
        }
        self.ghost_pos = pos + IVec2::Y;
    }

    pub fn active_block_pos(&self) -> [IVec2; 4] {
        [
            self.active_pos + self.active_blocks[0],
            self.active_pos + self.active_blocks[1],
            self.active_pos + self.active_blocks[2],
            self.active_pos + self.active_blocks[3],
        ]
    }

    pub fn ghost_block_pos(&self) -> [IVec2; 4] {
        [
            self.ghost_pos + self.active_blocks[0],
            self.ghost_pos + self.active_blocks[1],
            self.ghost_pos + self.active_blocks[2],
            self.ghost_pos + self.active_blocks[3],
        ]
    }

    pub fn playfield(&self) -> &[Option<TetrominoKind>] {
        &self.playfield
    }

    pub fn active_tetromino_kind(&self) -> TetrominoKind {
        self.active_tetromino_kind
    }

    pub fn score(&self) -> u32 {
        self.score
    }
}

impl ScoreKind {
    pub fn value(&self) -> u32 {
        use ScoreKind::*;
        match self {
            Single => 40,
            Double => 100,
            Triple => 300,
            Tetris => 1200,
        }
    }

    pub fn as_str(&self) -> &'static str {
        use ScoreKind::*;
        match self {
            Single => "Single",
            Double => "Double",
            Triple => "Triple",
            Tetris => "Tetris",
        }
    }
}

macro_rules! wall_kick_offsets {
    ($([$(($x:expr, $y:expr)),* $(,)?]),* $(,)?) => {
        [$([$(IVec2::new($x, $y)),*]),*]
    };
}

const WALL_KICK_OFFSETS: [[IVec2; 5]; 4] = wall_kick_offsets![
    [(0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
    [(0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
];

const I_WALL_KICK_OFFSETS: [[IVec2; 5]; 4] = wall_kick_offsets![
    [(0, 0), (-1, 0), (2, 0), (-1, -0), (2, 0)],
    [(-1, 0), (0, 0), (0, 0), (0, 1), (0, -2)],
    [(-1, 1), (1, 1), (-2, 1), (1, 0), (-2, 0)],
    [(0, 1), (0, 1), (0, 1), (0, -1), (0, 2)],
];

const TETROMINOS: [Tetromino; 7] = [
    Tetromino {
        kind: TetrominoKind::I,
        blocks: [
            IVec2::new(-1, 0),
            IVec2::new(0, 0),
            IVec2::new(1, 0),
            IVec2::new(2, 0),
        ],
    },
    Tetromino {
        kind: TetrominoKind::O,
        blocks: [
            IVec2::new(0, 0),
            IVec2::new(1, 0),
            IVec2::new(0, 1),
            IVec2::new(1, 1),
        ],
    },
    Tetromino {
        kind: TetrominoKind::Z,
        blocks: [
            IVec2::new(-1, 1),
            IVec2::new(0, 1),
            IVec2::new(0, 0),
            IVec2::new(1, 0),
        ],
    },
    Tetromino {
        kind: TetrominoKind::S,
        blocks: [
            IVec2::new(-1, 0),
            IVec2::new(0, 0),
            IVec2::new(0, 1),
            IVec2::new(1, 1),
        ],
    },
    Tetromino {
        kind: TetrominoKind::T,
        blocks: [
            IVec2::new(-1, 0),
            IVec2::new(0, 0),
            IVec2::new(1, 0),
            IVec2::new(0, 1),
        ],
    },
    Tetromino {
        kind: TetrominoKind::L,
        blocks: [
            IVec2::new(-1, 0),
            IVec2::new(0, 0),
            IVec2::new(1, 0),
            IVec2::new(1, 1),
        ],
    },
    Tetromino {
        kind: TetrominoKind::J,
        blocks: [
            IVec2::new(-1, 1),
            IVec2::new(-1, 0),
            IVec2::new(0, 0),
            IVec2::new(1, 0),
        ],
    },
];
