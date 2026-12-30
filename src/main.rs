use bevy::camera_controller::free_camera::{FreeCamera, FreeCameraPlugin};
use bevy::prelude::*;

#[derive(Component)]
struct Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(FreeCameraPlugin)
        .insert_resource(ClearColor(Color::srgb(0.5, 0.8, 1.0)))
        .add_systems(Update, moveplayer)
        .insert_resource(GlobalAmbientLight {
            brightness: 200.0,
            ..default()
        })
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 10.0, 25.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Mesh Stuff
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(50.0, 0.5, 50.0))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        MeshMaterial3d(materials.add(Color::srgb(0.0, 2.0, 0.0))),
    ));

    // Tree Chunk
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 5.0, 1.0))),
        Transform::from_xyz(0.0, 2.5, 0.0),
        MeshMaterial3d(materials.add(Color::srgb(3.0, 2.0, 0.0))),
    ));

    // Player
    commands.spawn((
        Player,
        Mesh3d(meshes.add(Capsule3d::new(1.0, 2.0))),
        Transform::from_xyz(10.0, 2.5, 0.0),
        MeshMaterial3d(materials.add(Color::srgb(5.0, 0.0, 0.0))),
    ));

    // Leaves
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(4.0))),
        Transform::from_xyz(0.0, 8.0, 0.0),
        MeshMaterial3d(materials.add(Color::srgb(0.0, 2.0, 0.0))),
    ));

    // Sun Stuff
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(0.0, 10.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn moveplayer(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player: Single<&mut Transform, With<Player>>,
) {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        dir.z -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        dir.z += 1.0;
    }

    if keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }

    if keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }
    player.translation += dir * 5.0 * time.delta_secs();
}
