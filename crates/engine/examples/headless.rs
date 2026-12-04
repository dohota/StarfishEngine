use engine::prelude::*;

#[derive(Component)]
struct Velocity(f32);

#[derive(Component)]
struct Player;

struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);

        app.add_systems(
            Update,
            (movement, print_position).chain(),
        );
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Player,
        Transform::from_xyz(0.0, 0.0, 0.0),
        Velocity(2.0),
    ));
}

fn movement(
    mut query: Query<(&mut Transform, &Velocity)>,
) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0;
    }
}

fn print_position(
    query: Query<&Transform, With<Player>>,
) {
    for transform in &query {
        println!(
            "Player position: {:?}",
            transform.translation
        );
    }
}

fn main() {
    let mut app = create_app();

    app.add_plugins(GamePlugin);

    prepare_app(&mut app);

    for _ in 0..5 {
        app.update();
    }
}