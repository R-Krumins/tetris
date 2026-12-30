use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::core::{
    GameCommand, GameState, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH, ScoreEvent, TetrominoKind,
};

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
        .add_observer(on_score)
        .run();
}

#[derive(Component)]
enum BlockIndex {
    Placed(usize),
    Active(usize),
    Ghost(usize),
}

#[derive(Component)]
struct ScoreText;

fn setup(mut cmd: Commands) {
    let playfield_width = PLAYFIELD_WIDTH as f32 * CELL_SIZE;
    let playfield_height = PLAYFIELD_HEIGHT as f32 * CELL_SIZE;
    // playfield
    cmd.spawn(Sprite::from_color(
        Color::srgb(0.2, 0.2, 0.2),
        Vec2::new(playfield_width, playfield_height),
    ));

    // score text
    cmd.spawn((
        ScoreText,
        Text2d::new("0"),
        Transform::from_xyz(0.0, playfield_height / 2.0 + 16.0, 2.0),
    ));

    // placed blocks
    for y in 0..PLAYFIELD_HEIGHT {
        for x in 0..PLAYFIELD_WIDTH {
            cmd.spawn((
                BlockIndex::Placed((y * PLAYFIELD_WIDTH + x) as usize),
                Sprite::from_color(Color::WHITE, Vec2::splat(CELL_SIZE - 2.0)),
                Transform::default().with_translation(grid_to_screen(x, y)),
                Visibility::Hidden,
            ));
        }
    }

    // active blocks
    for i in 0..4 {
        cmd.spawn((
            BlockIndex::Active(i),
            Sprite::from_color(Color::WHITE, Vec2::splat(CELL_SIZE - 2.0)),
            Transform::default(),
        ));
    }

    // active blocks
    for i in 0..4 {
        cmd.spawn((
            BlockIndex::Active(i),
            Sprite::from_color(Color::WHITE, Vec2::splat(CELL_SIZE - 2.0)),
            Transform::default(),
        ));
    }

    // ghost blocks
    for i in 0..4 {
        cmd.spawn((
            BlockIndex::Ghost(i),
            Sprite::from_color(Color::WHITE, Vec2::splat(CELL_SIZE - 2.0)),
            Transform::default(),
        ));
    }

    //camera
    cmd.spawn(Camera2d);
}

fn handle_input(
    input: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<GameState>,
    mut cmd: Commands,
    time: Res<Time>,
    mut timer1: Local<Timer>,
    mut timer2: Local<Timer>,
    mut prev_dir_key: Local<Option<KeyCode>>,
) {
    let delta = time.delta();

    // left/right
    let left = KeyCode::ArrowLeft;
    let right = KeyCode::ArrowRight;

    let active_dir_key = if input.just_pressed(left) {
        Some(left)
    } else if input.just_pressed(right) {
        Some(right)
    } else if let Some(prev) = *prev_dir_key
        && input.pressed(prev)
    {
        Some(prev)
    } else if input.pressed(left) {
        Some(left)
    } else if input.pressed(right) {
        Some(right)
    } else {
        None
    };

    let dir_changed = *prev_dir_key != active_dir_key;
    *prev_dir_key = active_dir_key;

    if let Some(key) = active_dir_key {
        let move_now = if dir_changed {
            *timer1 = Timer::from_seconds(0.2, TimerMode::Once);
            true
        } else if timer1.tick(delta).just_finished() {
            *timer1 = Timer::from_seconds(0.05, TimerMode::Once);
            true
        } else {
            false
        };

        if move_now {
            let movement = if key == left {
                GameCommand::MoveLeft
            } else {
                GameCommand::MoveRight
            };
            game.execute(movement);
        }
    }

    // rotation
    if input.just_pressed(KeyCode::ArrowUp) {
        game.execute(GameCommand::RotateRight);
    } else if input.just_pressed(KeyCode::KeyZ) {
        game.execute(GameCommand::RotateLeft);
    }

    // soft drop
    if input.pressed(KeyCode::ArrowDown) && timer2.tick(delta).just_finished() {
        if let Some(score_event) = game.execute(GameCommand::SoftDrop) {
            cmd.trigger(score_event);
        }
        *timer2 = Timer::from_seconds(0.05, TimerMode::Once);
    }

    // hard drop
    if input.just_pressed(KeyCode::Space) {
        if let Some(score_event) = game.execute(GameCommand::HardDrop) {
            cmd.trigger(score_event);
        }
    }
}

fn fall(input: Res<ButtonInput<KeyCode>>, mut game: ResMut<GameState>, mut cmd: Commands) {
    if !input.just_pressed(KeyCode::Space) {
        if let Some(score_event) = game.execute(GameCommand::SoftDrop) {
            cmd.trigger(score_event);
        }
    }
}

fn sync_visuals(
    blocks: Query<(&BlockIndex, &mut Sprite, &mut Visibility, &mut Transform)>,
    game: ResMut<GameState>,
) {
    let placed = game.playfield();
    let active = game.active_block_pos();
    let ghost = game.ghost_block_pos();
    let active_color = block_color(game.active_tetromino_kind());

    for (block_index, mut sprite, mut visiblity, mut transform) in blocks {
        match block_index {
            BlockIndex::Placed(idx) => {
                if let Some(kind) = placed[*idx] {
                    sprite.color = block_color(kind).into();
                    *visiblity = Visibility::Visible;
                } else {
                    *visiblity = Visibility::Hidden;
                }
            }
            BlockIndex::Active(idx) => {
                let pos = active[*idx];
                transform.translation = grid_to_screen(pos.x, pos.y);
                sprite.color = active_color.into();
            }
            BlockIndex::Ghost(idx) => {
                let pos = ghost[*idx];
                transform.translation = grid_to_screen(pos.x, pos.y);
                sprite.color = active_color.with_alpha(0.2).into();
            }
        }
    }
}

fn on_score(
    e: On<ScoreEvent>,
    mut score_text: Single<&mut Text2d, With<ScoreText>>,
    game: Res<GameState>,
) {
    score_text.0 = game.score().to_string();
    let text = format!("{} +{}", e.kind.as_str(), e.kind.value());
    info!(text);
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
