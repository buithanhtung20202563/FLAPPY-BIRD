use bevy::{prelude::*, window::WindowResolution};
use rand::Rng;

const WINDOW_WIDTH: f32 = 800.0;
const WINDOW_HEIGHT: f32 = 600.0;
const BIRD_SIZE: f32 = 30.0;
const PIPE_WIDTH: f32 = 80.0;
const PIPE_GAP: f32 = 180.0;
const GRAVITY: f32 = 1200.0;
const JUMP_VELOCITY: f32 = 400.0;
const PIPE_SPEED: f32 = 200.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Flappy Bird".to_string(),
                resolution: WindowResolution::new(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32)
                            .with_scale_factor_override(1.0),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Score(0))
        .insert_resource(GameState::Playing)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                bird_movement,
                bird_input,
                pipe_movement,
                spawn_pipes,
                collision_detection,
                update_score_text,
                restart_game,
            ),
        )
        .run();
}

#[derive(Resource)]
struct Score(u32);

#[derive(Resource, PartialEq)]
enum GameState {
    Playing,
    GameOver,
}

#[derive(Component)]
struct Bird {
    velocity: f32,
}

#[derive(Component)]
struct Pipe;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct GameOverText;

fn setup(mut commands: Commands) {
    // Camera
    commands.spawn(Camera2d);

    // Bird
    commands.spawn((
        Bird { velocity: 0.0 },
        Sprite {
            color: Color::srgb(1.0, 0.8, 0.0),
            custom_size: Some(Vec2::new(BIRD_SIZE, BIRD_SIZE)),
            ..default()
        },
        Transform::from_xyz(-200.0, 0.0, 0.0),
    ));

    // Score text
    commands.spawn((
        ScoreText,
        Text::new("Score: 0"),
        TextFont {
            font_size: 40.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));
}

fn bird_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut bird_query: Query<&mut Bird>,
    game_state: Res<GameState>,
) {
    if *game_state == GameState::Playing && keyboard.just_pressed(KeyCode::Space) {
            for mut bird in bird_query.iter_mut() {
                bird.velocity = JUMP_VELOCITY;
            }
    }
}


fn bird_movement(
    time: Res<Time>,
    mut bird_query: Query<(&mut Transform, &mut Bird)>,
    game_state: Res<GameState>,
) {
    if *game_state == GameState::Playing {
        for (mut transform, mut bird) in bird_query.iter_mut() {
            bird.velocity -= GRAVITY * time.delta_secs();
            transform.translation.y += bird.velocity * time.delta_secs();

            // Clamp bird position
            if transform.translation.y > WINDOW_HEIGHT / 2.0 - BIRD_SIZE / 2.0 {
                transform.translation.y = WINDOW_HEIGHT / 2.0 - BIRD_SIZE / 2.0;
                bird.velocity = 0.0;
            }
        }
    }
}

fn spawn_pipes(mut commands: Commands, time: Res<Time>, game_state: Res<GameState>) {

    if *game_state == GameState::Playing {
        static mut TIMER: f32 = 0.0;
        unsafe {
            TIMER += time.delta_secs();
            if TIMER >= 2.0 {
                TIMER = 0.0;

                let mut rng = rand::rng();
                let gap_y = rng.random_range(-150..150)as f32;

                // Top pipe
                commands.spawn((
                    Pipe,
                    Sprite {
                        color: Color::srgb(0.0, 0.8, 0.0),
                        custom_size: Some(Vec2::new(PIPE_WIDTH, WINDOW_HEIGHT)),
                        ..default()
                    },
                    Transform::from_xyz(
                        WINDOW_WIDTH / 2.0 + PIPE_WIDTH,
                        gap_y+ PIPE_GAP / 2.0 + WINDOW_HEIGHT / 2.0,
                        0.0,
                    ),
                ));

                // Bottom pipe
                commands.spawn((
                    Pipe,
                    Sprite {
                        color: Color::srgb(0.0, 0.8, 0.0),
                        custom_size: Some(Vec2::new(PIPE_WIDTH, WINDOW_HEIGHT)),
                        ..default()
                    },
                    Transform::from_xyz(
                        WINDOW_WIDTH / 2.0 + PIPE_WIDTH,
                        gap_y - PIPE_GAP / 2.0 - WINDOW_HEIGHT / 2.0,
                        0.0,
                    ),
                ));
            }
        }
    }
}

fn pipe_movement(
    time: Res<Time>,
    mut commands: Commands,
    mut pipe_query: Query<(Entity, &mut Transform), With<Pipe>>,
    game_state: Res<GameState>,
    mut score: ResMut<Score>,
) {
    if *game_state == GameState::Playing {
        for (entity, mut transform) in pipe_query.iter_mut() {
            transform.translation.x -= PIPE_SPEED * time.delta_secs();

            // Remove pipes that are off screen
            if transform.translation.x < -WINDOW_WIDTH / 2.0 - PIPE_WIDTH {
                commands.entity(entity).despawn();
                score.0 += 1;
            }
        }
    }
}

fn collision_detection(
    bird_query: Query<&Transform, With<Bird>>,
    pipe_query: Query<&Transform, With<Pipe>>,
    mut game_state: ResMut<GameState>,
    mut commands: Commands,
) {
    if *game_state == GameState::Playing {
        for bird_transform in bird_query.iter() {
            let bird_pos = bird_transform.translation;

            // Check ground collision
            if bird_pos.y < -WINDOW_HEIGHT / 2.0 + BIRD_SIZE / 2.0 {
                *game_state = GameState::GameOver;
                spawn_game_over_text(&mut commands);
                return;
            }

            // Check pipe collision
            for pipe_transform in pipe_query.iter() {
                let pipe_pos = pipe_transform.translation;

                if (bird_pos.x + BIRD_SIZE / 2.0 > pipe_pos.x - PIPE_WIDTH / 2.0)
                    && (bird_pos.x - BIRD_SIZE / 2.0 < pipe_pos.x + PIPE_WIDTH / 2.0)
                    && (bird_pos.y + BIRD_SIZE / 2.0 > pipe_pos.y - WINDOW_HEIGHT / 2.0)
                    && (bird_pos.y - BIRD_SIZE / 2.0 < pipe_pos.y + WINDOW_HEIGHT / 2.0)
                {
                    *game_state = GameState::GameOver;
                    spawn_game_over_text(&mut commands);
                    return;
                }
            }
        }
    }
}

fn spawn_game_over_text(commands: &mut Commands) {
    commands.spawn((
        GameOverText,
        Text::new("Game Over!\nPress R to Restart"),
        TextFont {
            font_size: 60.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.0, 0.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(250.0),
            left: Val::Px(150.0),
            ..default()
        },
    ));
}

fn update_score_text(mut query: Query<&mut Text, With<ScoreText>>, score: Res<Score>) {
    for mut text in query.iter_mut() {
        **text = format!("Score: {}", score.0 / 2); // Divide by 2 because we spawn 2 pipes
    }
}

fn restart_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<GameState>,
    mut score: ResMut<Score>,
    mut commands: Commands,
    bird_query: Query<Entity, With<Bird>>,
    pipe_query: Query<Entity, With<Pipe>>,
    game_over_query: Query<Entity, With<GameOverText>>,
) {
    if *game_state == GameState::GameOver && keyboard.just_pressed(KeyCode::KeyR) {
        // Reset game state
        *game_state = GameState::Playing;
        score.0 = 0;

        // Remove all pipes
        for entity in pipe_query.iter() {
            commands.entity(entity).despawn();
        }

        // Remove game over text
        for entity in game_over_query.iter() {
            commands.entity(entity).despawn();
        }

        // Reset bird
        for entity in bird_query.iter() {
            commands.entity(entity).despawn();
        }

        commands.spawn((
            Bird { velocity: 0.0 },
            Sprite {
                color: Color::srgb(1.0, 0.8, 0.0),
                custom_size: Some(Vec2::new(BIRD_SIZE, BIRD_SIZE)),
                ..default()
            },
            Transform::from_xyz(-200.0, 0.0, 0.0),
        ));
    }
}