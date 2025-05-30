use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_square)
        .run();
}

#[derive(Component)]
struct Moving;

fn setup(mut commands: Commands) {
    
    commands.spawn(Camera2d::default());

    
    commands.spawn((
        Sprite {
            color: Color::srgb(0.3, 0.5, 0.7),
            custom_size: Some(Vec2::new(100.0, 100.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        Moving,
    ));
}

fn move_square(mut query: Query<&mut Transform, With<Moving>>, time: Res<Time>) {
    for mut transform in &mut query {
        transform.translation.x += 100.0 * time.delta_secs();
    }
}
