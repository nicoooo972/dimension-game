use avian3d::character_controller::move_and_slide::{
    MoveAndSlide, MoveAndSlideConfig, MoveAndSlideHitResponse,
};
use avian3d::math::{AdjustPrecision, AsF32, Vector};
use avian3d::prelude::*;
use bevy::{
    camera::visibility::RenderLayers,
    color::palettes::tailwind,
    input::mouse::AccumulatedMouseMotion,
    light::NotShadowCaster,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use std::f32::consts::FRAC_PI_2;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            PhysicsDebugPlugin,
        ))
        .add_systems(Startup, (spawn_view_model, spawn_world_model))
        .add_systems(
            Update,
            (look_player, grab_cursor, interact_with_dimension_cube),
        )
        .add_systems(FixedUpdate, player_movement)
        .init_resource::<ActiveDimension>()
        .run();
}

#[derive(Component, Debug)]
struct Player;

#[derive(Component, Debug, Deref, DerefMut)]
struct CameraSensitivity(Vec2);

impl Default for CameraSensitivity {
    fn default() -> Self {
        Self(Vec2::new(0.003, 0.002))
    }
}

#[derive(Component, Debug)]
struct WorldModelCamera;

#[derive(Component, Debug)]
struct PlayerSpeed(f32);

impl Default for PlayerSpeed {
    fn default() -> Self {
        Self(2.0)
    }
}

#[derive(Component, Debug)]
struct PlayerJump(f32);

impl Default for PlayerJump {
    fn default() -> Self {
        Self(4.0)
    }
}

#[derive(Component, Debug, Default)]
struct PlayerVelocity {
    linear: Vec3,
}

#[derive(Component, Debug)]
struct Cube;

#[derive(Component, Debug)]
struct InteractionPrompt;

#[derive(Component, Debug)]
struct DimensionHud;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Dimension {
    #[default]
    Reality,
    Architecturale,
}

#[derive(Resource, Default)]
struct ActiveDimension(Dimension);

#[derive(Component)]
struct DimensionCubeViewModel;

#[derive(Component)]
struct Ground;

#[derive(Component)]
struct Wall;

const GRAVITY: f32 = 20.0;

const VIEW_MODEL_RENDER_LAYER: usize = 1;

const ROOM_SIZE: f32 = 30.0;
const WALL_HEIGHT: f32 = 6.0;
const WALL_THICKNESS: f32 = 0.5;

fn spawn_view_model(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube_mesh = meshes.add(Cuboid::new(0.08, 0.08, 0.08));
    let cube_material = materials.add(Color::from(tailwind::BLUE_300));

    commands.spawn((
        Player,
        CameraSensitivity::default(),
        Transform::from_xyz(0.0, 1.2, 0.0),
        Visibility::default(),
        PlayerSpeed::default(),
        PlayerJump::default(),
        PlayerVelocity::default(),
        RigidBody::Kinematic,
        Collider::capsule(0.4, 0.8),
        GravityScale(0.0),
        LockedAxes::ROTATION_LOCKED,
        TransformInterpolation,
        RotationInterpolation,
        children![
            (
                WorldModelCamera,
                Camera3d::default(),
                Projection::from(PerspectiveProjection {
                    fov: 90.0_f32.to_radians(),
                    ..default()
                }),
            ),
            (
                Camera3d::default(),
                Camera {
                    order: 1,
                    ..default()
                },
                Projection::from(PerspectiveProjection {
                    fov: 70.0_f32.to_radians(),
                    ..default()
                }),
                RenderLayers::layer(VIEW_MODEL_RENDER_LAYER),
            ),
            (
                DimensionCubeViewModel,
                Mesh3d(cube_mesh),
                MeshMaterial3d(cube_material),
                Transform::from_xyz(0.2, -0.1, -0.25),
                RenderLayers::layer(VIEW_MODEL_RENDER_LAYER),
                NotShadowCaster,
            ),
        ],
    ));
}

fn spawn_world_model(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.30, 0.33),
        perceptual_roughness: 0.5,
        ..default()
    });

    let wall_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.60, 0.55),
        perceptual_roughness: 0.9,
        ..default()
    });

    let floor_size = Vec3::new(ROOM_SIZE, WALL_THICKNESS, ROOM_SIZE);
    let floor = meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(30.0)));

    commands.spawn((
        Name::new("floor"),
        Ground,
        RigidBody::Static,
        Collider::cuboid(floor_size.x, floor_size.y, floor_size.z),
        Mesh3d(floor),
        MeshMaterial3d(floor_material.clone()),
        Transform::from_xyz(0.0, -WALL_THICKNESS / 2.0, 0.0),
    ));

    let cube = meshes.add(Cuboid::new(2.0, 1.0, 1.0));
    let cube_material = materials.add(Color::from(tailwind::BLUE_300));
    commands.spawn((
        Cube,
        RigidBody::Static,
        Collider::cuboid(2.0, 1.0, 1.0),
        Mesh3d(cube.clone()),
        MeshMaterial3d(cube_material.clone()),
        Transform::from_xyz(0.0, 0.25, -3.0),
    ));

    let half_room_size = ROOM_SIZE / 2.0;

    let walls: [(&str, Vec3, Vec3); 4] = [
        (
            "wall_north",
            Vec3::new(ROOM_SIZE + 2.0 * 0.5, WALL_HEIGHT, WALL_THICKNESS),
            Vec3::new(
                0.0,
                WALL_HEIGHT / 2.0,
                -half_room_size - WALL_THICKNESS / 2.0,
            ),
        ),
        (
            "wall_south",
            Vec3::new(ROOM_SIZE + 2.0 * 0.5, WALL_HEIGHT, WALL_THICKNESS),
            Vec3::new(
                0.0,
                WALL_HEIGHT / 2.0,
                half_room_size + WALL_THICKNESS / 2.0,
            ),
        ),
        (
            "wall_east",
            Vec3::new(WALL_THICKNESS, WALL_HEIGHT, ROOM_SIZE),
            Vec3::new(
                -half_room_size - WALL_THICKNESS / 2.0,
                WALL_HEIGHT / 2.0,
                0.0,
            ),
        ),
        (
            "wall_west",
            Vec3::new(WALL_THICKNESS, WALL_HEIGHT, ROOM_SIZE),
            Vec3::new(
                half_room_size + WALL_THICKNESS / 2.0,
                WALL_HEIGHT / 2.0,
                0.0,
            ),
        ),
    ];

    for (name, size, position) in walls {
        commands.spawn((
            Name::new(name),
            Wall,
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(wall_material.clone()),
            Transform::from_translation(position),
        ));
    }

    commands.spawn((
        InteractionPrompt,
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            right: px(12),
            display: Display::None,
            ..default()
        },
        Text::new(""),
    ));

    commands.spawn((
        DimensionHud,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(12),
            left: px(12),
            ..default()
        },
        Text::new(""),
    ));
}

fn player_movement(
    time: Res<Time<Fixed>>,
    input: Res<ButtonInput<KeyCode>>,
    cursor: Single<&CursorOptions>,
    player: Single<
        (
            Entity,
            &Collider,
            &PlayerSpeed,
            &PlayerJump,
            &mut PlayerVelocity,
            &mut Transform,
        ),
        With<Player>,
    >,
    move_and_slide: MoveAndSlide,
) {
    let (entity, collider, player_speed, player_jump, mut player_velocity, mut transform) =
        player.into_inner();

    if cursor.grab_mode != CursorGrabMode::Locked {
        return;
    }

    let dt = time.delta_secs();

    // horizontal
    let mut direction = Vec3::ZERO;

    if input.pressed(KeyCode::KeyW) {
        direction += *transform.forward();
    }

    if input.pressed(KeyCode::KeyA) {
        direction -= *transform.right();
    }

    if input.pressed(KeyCode::KeyS) {
        direction -= *transform.forward();
    }

    if input.pressed(KeyCode::KeyD) {
        direction += *transform.right();
    }

    direction.y = 0.0;

    player_velocity.linear.x = 0.0;
    player_velocity.linear.z = 0.0;

    //run
    let speed = player_speed.0
        * if input.pressed(KeyCode::ShiftLeft) {
            2.0
        } else {
            1.0
        };

    if direction != Vec3::ZERO {
        player_velocity.linear.x = direction.normalize().x * speed;
        player_velocity.linear.z = direction.normalize().z * speed;
    }

    //ground
    const GROUND_RAY_LENGTH: f32 = 0.3;
    const FEET_OFFSET: f32 = 1.0;

    let ray_origin = transform.translation - Vec3::Y * FEET_OFFSET;

    let filter = SpatialQueryFilter::from_excluded_entities([entity]);
    let on_ground = move_and_slide
        .spatial_query
        .cast_ray(
            ray_origin.adjust_precision(),
            Dir3::NEG_Y,
            GROUND_RAY_LENGTH,
            true,
            &filter,
        )
        .is_some();

    //jump
    if on_ground {
        player_velocity.linear.y = 0.0;
        if input.just_pressed(KeyCode::Space) {
            player_velocity.linear.y = player_jump.0;
        }
    } else {
        player_velocity.linear.y -= GRAVITY * dt;
    }

    let (_, yaw, _) = transform.rotation.to_euler(EulerRot::YXZ);
    let yaw_rotation = Quat::from_rotation_y(yaw);

    let out = move_and_slide.move_and_slide(
        collider,
        transform.translation.adjust_precision(),
        yaw_rotation.adjust_precision(),
        Vector::from(player_velocity.linear).adjust_precision(),
        time.delta(),
        &MoveAndSlideConfig::default(),
        &filter,
        |_| MoveAndSlideHitResponse::Accept,
    );

    transform.translation = out.position.f32();

    let projected = out.projected_velocity.f32();
    player_velocity.linear.x = projected.x;
    player_velocity.linear.z = projected.z;
}

fn look_player(
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    player: Single<(&mut Transform, &CameraSensitivity), With<Player>>,
) {
    let (mut transform, camera_sensitivity) = player.into_inner();

    let delta = accumulated_mouse_motion.delta;

    if delta != Vec2::ZERO {
        let delta_yaw = -delta.x * camera_sensitivity.x;
        let delta_pitch = -delta.y * camera_sensitivity.y;

        let (yaw, pitch, roll) = transform.rotation.to_euler(EulerRot::YXZ);
        let yaw = yaw + delta_yaw;

        const PITCH_MAX: f32 = FRAC_PI_2 - 0.01;

        let pitch = (pitch + delta_pitch).clamp(-PITCH_MAX, PITCH_MAX);

        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }
}

fn grab_cursor(
    mut cursor_options: Single<&mut CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
    key: Res<ButtonInput<KeyCode>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        cursor_options.visible = false;
        cursor_options.grab_mode = CursorGrabMode::Locked;
    }
    if key.just_pressed(KeyCode::Escape) {
        cursor_options.visible = true;
        cursor_options.grab_mode = CursorGrabMode::None;
    }
}

fn interact_with_dimension_cube(
    mut cube: Single<&mut Transform, With<DimensionCubeViewModel>>,
    interaction: Res<ButtonInput<KeyCode>>,
    mut active: ResMut<ActiveDimension>,
    hud: Single<&mut Text, (With<DimensionHud>, Without<InteractionPrompt>)>,
    mut wall: Query<(Entity, &Name, &mut Visibility), With<Wall>>,
    mut commands: Commands,
) {
    if interaction.just_pressed(KeyCode::KeyE) {
        cube.rotate_x(FRAC_PI_2);
        active.0 = match active.0 {
            Dimension::Reality => Dimension::Architecturale,
            Dimension::Architecturale => Dimension::Reality,
        };
        *hud.into_inner() = Text::new(match active.0 {
            Dimension::Reality => "Dimension: Realite",
            Dimension::Architecturale => "Dimension: Architecturale",
        });

        for (_, name, mut visibility) in &mut wall {
            if name.as_str() == "wall_east" {
                *visibility = if active.0 == Dimension::Architecturale {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
        }

        for (entity, name, _) in &mut wall {
            if name.as_str() == "wall_east" {
                if active.0 == Dimension::Architecturale {
                    commands.entity(entity).insert(ColliderDisabled);
                } else {
                    commands.entity(entity).remove::<ColliderDisabled>();
                }
            }
        }
    }
}
