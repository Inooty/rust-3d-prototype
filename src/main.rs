use bevy::prelude::*;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Velocity {
    y: f32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::srgb(0.5, 0.8, 1.0)))
        .add_systems(Update, moveplayer)
        .add_systems(Update, gravity)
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
        Velocity { y: 0.0 },
        Mesh3d(meshes.add(Capsule3d::new(1.0, 2.0))),
        Transform::from_xyz(10.0, 7.5, 0.0),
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
        Transform::from_xyz(15.0, 10.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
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

fn gravity(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player: Single<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let (mut pos, mut vel) = player.into_inner();
    let dt = time.delta_secs();

    vel.y -= 20.0 * dt;
    pos.translation.y += vel.y * dt;

    if pos.translation.y < 2.25 {
        pos.translation.y = 2.25;
        vel.y = 0.0;
    }

    if keys.just_pressed(KeyCode::Space) && pos.translation.y <= 2.25 {
        vel.y += 10.0;
    }
}
