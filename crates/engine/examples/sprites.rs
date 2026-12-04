use engine::desktop::{WindowConfig, run_desktop};
use engine::prelude::*;
use engine::render2d::glam::Vec2;

#[derive(Component)]
struct Player;
#[derive(Resource)]
struct GridCount(usize);
fn setup(mut commands: Commands, count: Res<GridCount>) {
    commands.spawn((
        Camera2d {
            height: 600.,
            active: true,
        },
        Transform::default(),
    ));
    let mut player = Sprite::new(Vec2::splat(35.), [1.0, 0.65, 0.08, 1.0]);
    player.layer = 1;
    commands.spawn((Player, player, Transform::default()));
    let side = (count.0 as f32).sqrt().ceil().max(1.) as usize;
    commands.spawn_batch((0..count.0).map(move |i| {
        let x = (i % side) as f32 * 24. - side as f32 * 12.;
        let y = (i / side) as f32 * 24. - side as f32 * 12.;
        (
            Sprite::new(Vec2::splat(16.), [0.10, 0.36, 0.65, 1.0]),
            Transform::from_xyz(x, y, 0.),
        )
    }));
}
fn move_player(
    input: Res<InputState>,
    time: Res<Time<Fixed>>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    let dir = Vec2::new(input.axis(Key::A, Key::D), input.axis(Key::S, Key::W)).normalize_or_zero();
    if dir == Vec2::ZERO {
        return;
    }
    for mut p in &mut players {
        p.translation += (dir * (240. * time.delta_secs())).extend(0.);
    }
}
fn move_camera(
    input: Res<InputState>,
    time: Res<Time>,
    mut cameras: Query<(&mut Camera2d, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let dir = Vec2::new(
        input.axis(Key::Left, Key::Right),
        input.axis(Key::Down, Key::Up),
    )
    .normalize_or_zero();
    let zoom = input.axis(Key::Q, Key::E);
    for (mut camera, mut transform) in &mut cameras {
        if dir != Vec2::ZERO {
            transform.translation += (dir * (camera.height * dt)).extend(0.);
        }
        if zoom != 0. {
            camera.height = (camera.height * (zoom * dt).exp()).clamp(100., 20000.);
        }
    }
}
fn exit_on_escape(input: Res<InputState>, mut exit: MessageWriter<engine::app::AppExit>) {
    if input.just_pressed(Key::Escape) {
        exit.write(engine::app::AppExit::Success);
    }
}
fn main() {
    let mut app = create_app();
    let count = std::env::var("STARFISH_SPRITES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10_000usize);
    app.insert_resource(GridCount(count));
    app.add_systems(Startup, setup)
        .add_systems(FixedUpdate, move_player)
        .add_systems(Update, (move_camera, exit_on_escape));
    engine::platform::block_on(run_desktop(app, WindowConfig::default())).expect("Engine failed");
}
