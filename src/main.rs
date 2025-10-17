mod world;
mod ui;
mod movement;

use bevy::prelude::*;
use bevy_egui::EguiPlugin;

use world::World;
use ui::{UIState, RaycastInfo};
use movement::{CameraController, MouseState};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "3D Voxel Editor".into(),
                resolution: (1600.0, 900.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin)
        .init_resource::<World>()
        .init_resource::<UIState>()
        .init_resource::<MouseState>()
        .init_resource::<RaycastInfo>()
        .add_systems(Startup, setup)
        .add_systems(Update, (
            raycast_system,
            handle_block_editing,
            ui::ui_system,
            movement::camera_movement,
            movement::camera_look,
        ))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 15.0, 20.0)
                .looking_at(Vec3::new(0.0, 5.0, 0.0), Vec3::Y),
            ..default()
        },
        CameraController { sensitivity: 0.003 },
    ));

    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 20000.0,
            ..default()
        },
        transform: Transform::from_rotation(Quat::from_euler(
            EulerRot::ZYX,
            0.0,
            std::f32::consts::PI / 4.0,
            -std::f32::consts::PI / 4.0,
        )),
        ..default()
    });

    world::create_blocks_mesh(&mut commands, &mut meshes, &mut materials);
}

fn handle_block_editing(
    mouse_input: Res<Input<MouseButton>>,
    mut world: ResMut<World>,
    ui_state: Res<UIState>,
    camera_query: Query<&Transform, With<CameraController>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if let Ok(camera_transform) = camera_query.get_single() {
        if mouse_input.just_pressed(MouseButton::Left) {
            let forward = camera_transform.forward();
            let placement_pos = (
                (camera_transform.translation.x + forward.x * 5.0).round() as i32,
                (camera_transform.translation.y + forward.y * 5.0).round() as i32,
                (camera_transform.translation.z + forward.z * 5.0).round() as i32,
            );

            world.blocks.insert(placement_pos, ui_state.selected_block_type);

            let mesh = meshes.add(Mesh::from(shape::Cube { size: 1.0 }));
            let material = materials.add(StandardMaterial {
                base_color: ui_state.selected_block_type.color(),
                ..default()
            });

            commands.spawn(PbrBundle {
                mesh,
                material,
                transform: Transform::from_xyz(
                    placement_pos.0 as f32,
                    placement_pos.1 as f32,
                    placement_pos.2 as f32,
                ),
                ..default()
            });
        }
        if mouse_input.just_pressed(MouseButton::Middle) {
            let forward = camera_transform.forward();
            let removal_pos = (
                (camera_transform.translation.x + forward.x * 5.0).round() as i32,
                (camera_transform.translation.y + forward.y * 5.0).round() as i32,
                (camera_transform.translation.z + forward.z * 5.0).round() as i32,
            );
            world.blocks.remove(&removal_pos);
        }
    }
}

fn raycast_system(
    camera_query: Query<&Transform, With<CameraController>>,
    world: Res<World>,
    mut raycast_info: ResMut<RaycastInfo>,
) {
    if let Ok(camera_transform) = camera_query.get_single() {
        let start = camera_transform.translation;
        let forward = camera_transform.forward();

        let max_distance = 50.0;
        let step = 0.5;
        let mut current_distance = 0.0;

        raycast_info.looking_at_pos = None;
        raycast_info.looking_at_block = None;

        while current_distance < max_distance {
            let point = start + forward * current_distance;
            let block_pos = (
                point.x.round() as i32,
                point.y.round() as i32,
                point.z.round() as i32,
            );

            if let Some(&block_type) = world.blocks.get(&block_pos) {
                if block_type != world::BlockType::Empty {
                    raycast_info.looking_at_pos = Some(block_pos);
                    raycast_info.looking_at_block = Some(block_type);
                    break;
                }
            }

            current_distance += step;
        }
    }
}
