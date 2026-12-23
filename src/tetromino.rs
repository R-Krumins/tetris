use bevy::color::palettes::css;

pub struct TetrominoData {
    pub kind: TetrominoKind,
    pub blocks: [(i32, i32); 4],
    pub color: bevy::color::Srgba,
}

pub enum TetrominoKind {
    I,
    J,
    L,
    O,
    S,
    Z,
    T,
}

pub const TETROMINOS: &[TetrominoData] = &[
    TetrominoData {
        kind: TetrominoKind::I,
        blocks: [(-1, 0), (0, 0), (1, 0), (2, 0)],
        color: css::LIGHT_BLUE,
    },
    TetrominoData {
        kind: TetrominoKind::J,
        blocks: [(-1, 1), (-1, 0), (0, 0), (1, 0)],
        color: css::DARK_BLUE,
    },
    TetrominoData {
        kind: TetrominoKind::L,
        blocks: [(1, 1), (0, 0), (1, 0), (1, 1)],
        color: css::ORANGE,
    },
    TetrominoData {
        kind: TetrominoKind::O,
        blocks: [(1, 0), (1, 1), (0, 0), (1, 0)],
        color: css::YELLOW,
    },
    TetrominoData {
        kind: TetrominoKind::S,
        blocks: [(1, 0), (1, 1), (-1, 0), (0, 0)],
        color: css::GREEN,
    },
    TetrominoData {
        kind: TetrominoKind::Z,
        blocks: [(-1, 1), (0, 1), (0, 0), (1, 0)],
        color: css::RED,
    },
    TetrominoData {
        kind: TetrominoKind::T,
        blocks: [(0, 1), (0, -1), (0, 0), (1, 0)],
        color: css::MAGENTA,
    },
];
