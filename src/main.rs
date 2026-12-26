use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::core::{GameCommand, GameState, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH, TetrominoKind};

const CELL_SIZE: f32 = 32.0;

mod core;

fn main() {
    App::new()
        .insert_resource(GameState::new())
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                handle_input,
                fall.run_if(on_timer(Duration::from_millis(500))),
            ),
        )
        .add_systems(PostUpdate, sync_visuals)
        .run();
}

#[derive(Component)]
struct PlacedBlockIndex(usize);

#[derive(Component)]
struct ActiveBlockIndex(usize);

fn setup(mut cmd: Commands) {
    // playfield
    cmd.spawn(Sprite::from_color(
        Color::srgb(0.2, 0.2, 0.2),
        Vec2::new(
            PLAYFIELD_WIDTH as f32 * CELL_SIZE,
            PLAYFIELD_HEIGHT as f32 * CELL_SIZE,
        ),
    ));

    // placed blocks
    for y in 0..PLAYFIELD_HEIGHT {
        for x in 0..PLAYFIELD_WIDTH {
            cmd.spawn((
                PlacedBlockIndex((y * PLAYFIELD_WIDTH + x) as usize),
                Sprite::from_color(Color::WHITE, Vec2::splat(CELL_SIZE - 2.0)),
                Transform::default().with_translation(grid_to_screen(x, y)),
                Visibility::Hidden,
            ));
        }
    }

    // active blocks
    for i in 0..4 {
        cmd.spawn((
            ActiveBlockIndex(i),
            Sprite::from_color(Color::WHITE, Vec2::splat(CELL_SIZE - 2.0)),
            Transform::default(),
        ));
    }

    //camera
    cmd.spawn(Camera2d);
}

fn handle_input(input: Res<ButtonInput<KeyCode>>, mut game: ResMut<GameState>) {
    if input.just_pressed(KeyCode::ArrowRight) {
        game.execute(GameCommand::MoveRight);
    } else if input.just_pressed(KeyCode::ArrowLeft) {
        game.execute(GameCommand::MoveLeft);
    }

    if input.just_pressed(KeyCode::ArrowUp) {
        game.execute(GameCommand::RotateRight);
    } else if input.just_pressed(KeyCode::KeyZ) {
        game.execute(GameCommand::RotateLeft);
    }

    if input.just_pressed(KeyCode::Space) {
        game.execute(GameCommand::HardDrop);
    } else if input.just_pressed(KeyCode::ArrowDown) {
        game.execute(GameCommand::SoftDrop);
    }
}

fn fall(input: Res<ButtonInput<KeyCode>>, mut game: ResMut<GameState>) {
    if !input.just_pressed(KeyCode::Space) {
        game.execute(GameCommand::SoftDrop);
    }
}

fn sync_visuals(
    placed_blocks: Query<(&mut Sprite, &mut Visibility, &PlacedBlockIndex)>,
    active_blocks: Query<
        (&mut Sprite, &mut Transform, &ActiveBlockIndex),
        Without<PlacedBlockIndex>,
    >,
    game: ResMut<GameState>,
) {
    let playfield = game.playfield();
    for (mut sprite, mut visiblity, idx) in placed_blocks {
        if let Some(tetromino_kind) = playfield[idx.0] {
            sprite.color = block_color(tetromino_kind).into();
            *visiblity = Visibility::Visible;
        } else {
            *visiblity = Visibility::Hidden;
        }
    }

    let active = game.active_block_pos();
    let color = block_color(game.active_tetromino_kind());
    for (mut sprite, mut transform, idx) in active_blocks {
        let pos = active[idx.0];
        transform.translation = grid_to_screen(pos.x, pos.y);
        sprite.color = color.into();
    }
}

fn block_color(kind: TetrominoKind) -> Srgba {
    use TetrominoKind::*;
    use bevy::color::palettes::css;
    match kind {
        I => css::LIGHT_BLUE,
        J => css::DARK_BLUE,
        L => css::ORANGE,
        O => css::YELLOW,
        S => css::GREEN,
        Z => css::RED,
        T => css::MAGENTA,
    }
}

fn grid_to_screen(x: i32, y: i32) -> Vec3 {
    let origin = -Vec2::new(PLAYFIELD_WIDTH as f32, PLAYFIELD_HEIGHT as f32) / 2.0 * CELL_SIZE
        + CELL_SIZE / 2.0;
    let pos = origin + Vec2::new(x as f32, y as f32) * CELL_SIZE;
    pos.extend(1.0)
}
