use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::tetromino::TETROMINOS;

mod tetromino;

const CELL_SIZE: f32 = 32.0;
const PLAYFIELD_SIZE: IVec2 = IVec2::new(10, 20);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                move_block,
                block_fall.run_if(on_timer(Duration::from_millis(500))),
            ),
        )
        .add_systems(PostUpdate, update_falling_block_visuals)
        .run();
}

#[derive(Resource)]
struct Playfield {
    cells: Vec<bool>,
}

#[derive(Component)]
struct PlayfieldPos(IVec2);

#[derive(Component)]
struct Block;

#[derive(Component)]
struct FallingBlock;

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

    for (x, y) in tetromino.blocks {
        let pos = IVec2::new(4 + x, 21 + y);
        cmd.spawn((
            FallingBlock,
            PlayfieldPos(pos),
            Sprite::from_color(tetromino.color, Vec2::splat(CELL_SIZE)),
            Transform::default(),
        ));
    }
}

fn playfield_to_screen(playfield_pos: IVec2) -> Vec2 {
    let origin: Vec2 = -PLAYFIELD_SIZE.as_vec2() / 2.0 * CELL_SIZE + CELL_SIZE / 2.0;
    origin + playfield_pos.as_vec2() * CELL_SIZE
}

fn block_fall(blocks: Query<&mut PlayfieldPos, With<FallingBlock>>) {
    if blocks.iter().all(|pos| pos.0.y > 0) {
        for mut pos in blocks {
            pos.0.y -= 1;
        }
    }
}

fn move_block(
    blocks: Query<&mut PlayfieldPos, With<FallingBlock>>,
    input: Res<ButtonInput<KeyCode>>,
) {
    let mut delta = IVec2::ZERO;

    if input.just_pressed(KeyCode::ArrowLeft) {
        delta.x = -1;
    } else if input.just_pressed(KeyCode::ArrowRight) {
        delta.x = 1;
    }

    for mut pos in blocks {
        pos.0 += delta;
    }
}

fn update_falling_block_visuals(
    blocks: Query<(&mut Transform, &PlayfieldPos), With<FallingBlock>>,
) {
    for (mut transform, playfield_pos) in blocks {
        transform.translation = playfield_to_screen(playfield_pos.0).extend(1.0);
    }
}

impl Default for Playfield {
    fn default() -> Self {
        Self {
            cells: Vec::with_capacity(PLAYFIELD_SIZE.element_product() as usize),
        }
    }
}
