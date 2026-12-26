use bevy::{color::palettes::css, math::IVec2};

pub struct TetrominoData {
    pub kind: TetrominoKind,
    pub blocks: [IVec2; 4],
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
        blocks: into([(-1, 0), (0, 0), (1, 0), (2, 0)]),
        color: css::LIGHT_BLUE,
    },
    TetrominoData {
        kind: TetrominoKind::J,
        blocks: into([(-1, 1), (-1, 0), (0, 0), (1, 0)]),
        color: css::DARK_BLUE,
    },
    TetrominoData {
        kind: TetrominoKind::L,
        blocks: into([(1, 1), (0, 0), (1, 0), (1, 1)]),
        color: css::ORANGE,
    },
    TetrominoData {
        kind: TetrominoKind::O,
        blocks: into([(1, 0), (1, 1), (0, 0), (1, 0)]),
        color: css::YELLOW,
    },
    TetrominoData {
        kind: TetrominoKind::S,
        blocks: into([(1, 0), (1, 1), (-1, 0), (0, 0)]),
        color: css::GREEN,
    },
    TetrominoData {
        kind: TetrominoKind::Z,
        blocks: into([(-1, 1), (0, 1), (0, 0), (1, 0)]),
        color: css::RED,
    },
    TetrominoData {
        kind: TetrominoKind::T,
        blocks: into([(0, 1), (0, -1), (0, 0), (1, 0)]),
        color: css::MAGENTA,
    },
];

const fn into(i: [(i32, i32); 4]) -> [IVec2; 4] {
    [
        IVec2::new(i[0].0, i[0].1),
        IVec2::new(i[1].0, i[1].1),
        IVec2::new(i[2].0, i[2].1),
        IVec2::new(i[3].0, i[3].1),
    ]
}
