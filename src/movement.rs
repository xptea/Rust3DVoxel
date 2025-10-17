use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::input::mouse::MouseWheel;

#[derive(Component)]
pub struct CameraController {
    pub sensitivity: f32,
}

#[derive(Resource, Default)]
pub struct MouseState {
}

pub fn camera_movement(
    keyboard_input: Res<Input<KeyCode>>,
    mut scroll_events: EventReader<MouseWheel>,
    mut query: Query<(&mut Transform, &CameraController)>,
    ui_state: Res<crate::ui::UIState>,
    time: Res<Time>,
) {
    let mut scroll_forward = 0.0;
    for event in scroll_events.read() {
        scroll_forward += event.y;
    }

    for (mut transform, _controller) in query.iter_mut() {
        let mut movement = Vec3::ZERO;
        let mut speed_multiplier = 1.0;

        if keyboard_input.pressed(KeyCode::W) {
            movement += transform.forward();
        }
        if keyboard_input.pressed(KeyCode::S) {
            movement -= transform.forward();
        }
        if keyboard_input.pressed(KeyCode::A) {
            movement -= transform.right();
        }
        if keyboard_input.pressed(KeyCode::D) {
            movement += transform.right();
        }
        if keyboard_input.pressed(KeyCode::Space) || keyboard_input.pressed(KeyCode::E) {
            movement += Vec3::Y;
        }
        if keyboard_input.pressed(KeyCode::Q) {
            movement -= Vec3::Y;
        }

        if keyboard_input.pressed(KeyCode::ShiftLeft) {
            speed_multiplier = 1.5;
        }

        if scroll_forward != 0.0 {
            movement += transform.forward() * scroll_forward * 10.0;
        }

        let delta_time = time.delta_seconds();
        let speed = ui_state.camera_speed * speed_multiplier;

        if movement != Vec3::ZERO {
            transform.translation += movement.normalize_or_zero() * speed * delta_time;
        }
    }
}

pub fn camera_look(
    mouse_input: Res<Input<MouseButton>>,
    mut mouse_motion_events: EventReader<MouseMotion>,
    mut query: Query<(&mut Transform, &CameraController)>,
) {
    if !mouse_input.pressed(MouseButton::Right) {
        return;
    }

    let mut delta_x = 0.0;
    let mut delta_y = 0.0;

    for motion in mouse_motion_events.read() {
        delta_x += motion.delta.x;
        delta_y += motion.delta.y;
    }

    if delta_x == 0.0 && delta_y == 0.0 {
        return;
    }

    for (mut transform, controller) in query.iter_mut() {
        let pos = transform.translation;
        let rot = transform.rotation;

        let yaw = Quat::from_axis_angle(Vec3::Y, -delta_x * controller.sensitivity);
        let pitch = Quat::from_axis_angle(Vec3::X, -delta_y * controller.sensitivity);

        let new_rot = yaw * rot * pitch;

        transform.rotation = new_rot;
        transform.translation = pos;
    }
}
