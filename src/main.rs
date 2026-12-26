use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::tetromino::TETROMINOS;

mod tetromino;

const CELL_SIZE: f32 = 32.0;
const PLAYFIELD_SIZE: IVec2 = IVec2::new(10, 20);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(FallTimer(Timer::from_seconds(0.5, TimerMode::Repeating)))
        .add_systems(Startup, setup)
        .add_systems(Update, move_falling_tetromino)
        .add_systems(PostUpdate, update_falling_block_visuals)
        .add_observer(on_land)
        .run();
}

#[derive(Resource)]
struct Playfield {
    cells: Vec<bool>,
}

#[derive(Component)]
struct Block;

#[derive(Component)]
struct FallingBlock(usize);

#[derive(Clone, Component)]
struct FallingTetromino {
    pos: IVec2,
    block_pos: [IVec2; 4],
}

#[derive(Event)]
struct LandEvent;

#[derive(Resource, Deref, DerefMut)]
struct FallTimer(Timer);

fn setup(mut cmd: Commands) {
    cmd.insert_resource(Playfield::default());

    cmd.spawn((
        Sprite::from_color(
            Color::srgb(0.1, 0.1, 0.1),
            PLAYFIELD_SIZE.as_vec2() * CELL_SIZE,
        ),
        Transform::default(),
    ));

    cmd.spawn(Camera2d);

    let tetromino = &TETROMINOS[1];

    cmd.spawn(FallingTetromino {
        pos: IVec2::new(4, 21),
        block_pos: tetromino.blocks,
    });

    for i in 0..4 {
        cmd.spawn((
            FallingBlock(i),
            Sprite::from_color(tetromino.color, Vec2::splat(CELL_SIZE)),
            Transform::default(),
        ));
    }
}

fn playfield_to_screen(playfield_pos: IVec2) -> Vec2 {
    let origin: Vec2 = -PLAYFIELD_SIZE.as_vec2() / 2.0 * CELL_SIZE + CELL_SIZE / 2.0;
    origin + playfield_pos.as_vec2() * CELL_SIZE
}

fn move_falling_tetromino(
    mut falling_tetromino: Single<&mut FallingTetromino>,
    playfield: Res<Playfield>,
    input: Res<ButtonInput<KeyCode>>,
    mut fall_timer: ResMut<FallTimer>,
    time: Res<Time>,
    mut cmd: Commands,
) {
    let mut ft = falling_tetromino.clone();

    // HARD DROP
    if input.just_pressed(KeyCode::Space) {
        let min_y = falling_tetromino
            .block_pos
            .iter()
            .map(|pos| pos.y)
            .min()
            .unwrap()
            .abs();

        for i in (min_y..ft.pos.y).rev() {
            ft.pos.y = i;
            if ft.collided(&playfield) {
                falling_tetromino.pos.y = i + 1;
                cmd.trigger(LandEvent);
                return;
            }
        }

        falling_tetromino.pos.y = min_y;
        cmd.trigger(LandEvent);
        return;
    }

    // ROTATE
    if input.just_pressed(KeyCode::ArrowUp) {
        for pos in ft.block_pos.iter_mut() {
            *pos = pos.perp();
        }
    } else if input.just_pressed(KeyCode::KeyZ) {
        for pos in ft.block_pos.iter_mut() {
            *pos = -pos.perp();
        }
    }

    // LEFT, RIGHT
    if input.just_pressed(KeyCode::ArrowLeft) {
        ft.pos.x -= 1;
    } else if input.just_pressed(KeyCode::ArrowRight) {
        ft.pos.x += 1;
    }

    if ft.in_bounds() && !ft.collided(&playfield) {
        **falling_tetromino = ft.clone();
    }

    if fall_timer.just_finished() {
        if falling_tetromino.pos.y >= PLAYFIELD_SIZE.y {
            falling_tetromino.pos.y -= 1;
            return;
        }

        ft.pos.y -= 1;

        if ft.block_pos.iter().any(|pos| ft.pos.y + pos.y < 0) || ft.collided(&playfield) {
            cmd.trigger(LandEvent);
        } else {
            falling_tetromino.pos.y -= 1;
        }
    }

    fall_timer.tick(time.delta());
}

fn update_falling_block_visuals(
    ft: Single<&FallingTetromino>,
    visual_blocks: Query<(&mut Transform, &FallingBlock)>,
) {
    for (mut transform, idx) in visual_blocks {
        let pos = ft.pos + ft.block_pos[idx.0];
        transform.translation = playfield_to_screen(pos).extend(1.0);
    }
}

fn on_land(
    _: On<LandEvent>,
    mut playfield: ResMut<Playfield>,
    mut falling_tetromino: Single<&mut FallingTetromino>,
    falling_blocks: Query<Entity, With<FallingBlock>>,
    mut fall_timer: ResMut<FallTimer>,
    mut cmd: Commands,
    mut i: Local<usize>,
) {
    // update playfield data
    for pos in falling_tetromino.block_pos {
        let p = falling_tetromino.pos + pos;
        let x = p.x as usize;
        let y = p.y as usize;
        let w = PLAYFIELD_SIZE.x as usize;
        playfield.cells[y * w + x] = true;
    }

    // make visuals into non falling blocks
    for entity in falling_blocks {
        cmd.entity(entity).remove::<FallingBlock>();
        cmd.entity(entity).insert(Block);
    }

    let new_tetromino = &TETROMINOS[*i % TETROMINOS.len()];
    *i += 1;

    **falling_tetromino = FallingTetromino {
        pos: IVec2::new(4, 21),
        block_pos: new_tetromino.blocks,
    };

    for i in 0..4 {
        cmd.spawn((
            FallingBlock(i),
            Sprite::from_color(new_tetromino.color, Vec2::splat(CELL_SIZE)),
            Transform::default(),
        ));
    }

    fall_timer.reset();
}

impl Default for Playfield {
    fn default() -> Self {
        Self {
            cells: vec![false; PLAYFIELD_SIZE.element_product() as usize],
        }
    }
}

impl FallingTetromino {
    fn in_bounds(&self) -> bool {
        self.block_pos.iter().all(|pos| {
            let p = self.pos + pos;
            p.y >= 0 && p.x >= 0 && p.x < PLAYFIELD_SIZE.x
        })
    }

    fn collided(&self, pl: &Playfield) -> bool {
        let check = |idx| {
            let p: IVec2 = self.pos + self.block_pos[idx];
            if p.y >= PLAYFIELD_SIZE.y {
                return false;
            }
            let i = (p.y * PLAYFIELD_SIZE.x + p.x) as usize;
            pl.cells[i]
        };
        check(0) || check(1) || check(2) || check(3)
    }
}
