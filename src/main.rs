use bevy::prelude::*;

#[derive(Component)]
struct Mover;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_movers)
        .run();
}

fn setup(mut commands: Commands) {

    commands.spawn((Camera2d::default(), Transform::default(), GlobalTransform::default()));


    commands.spawn((
        Sprite {
            color: Color::srgb(1.0, 0.0, 0.0),
            custom_size: Some(Vec2::new(50.0, 50.0)),
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        GlobalTransform::default(),
        Mover,
    ));
}

fn move_movers(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Mover>>,
) {
    let delta = time.delta_secs();
    for mut transform in query.iter_mut() {
        transform.translation.x += 150.0 * delta;
    }
}
