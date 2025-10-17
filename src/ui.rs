use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

#[derive(Resource)]
pub struct UIState {
    pub selected_block_type: crate::world::BlockType,
    pub show_grid: bool,
    pub camera_speed: f32,
}

#[derive(Resource, Default)]
pub struct RaycastInfo {
    pub looking_at_pos: Option<(i32, i32, i32)>,
    pub looking_at_block: Option<crate::world::BlockType>,
}

impl Default for UIState {
    fn default() -> Self {
        UIState {
            selected_block_type: crate::world::BlockType::Stone,
            show_grid: true,
            camera_speed: 50.0,
        }
    }
}

pub fn ui_system(
    mut contexts: EguiContexts,
    mut ui_state: ResMut<UIState>,
    world: Res<crate::world::World>,
    camera_query: Query<&Transform, With<crate::movement::CameraController>>,
    raycast_info: Res<RaycastInfo>,
) {
    egui::TopBottomPanel::top("header").show(contexts.ctx_mut(), |ui| {
        ui.horizontal(|ui| {
            ui.heading("🎮 Voxel Editor");
            ui.separator();

            ui.label("Block Type:");
            ui.selectable_value(&mut ui_state.selected_block_type, crate::world::BlockType::Stone, "🪨 Stone");
            ui.selectable_value(&mut ui_state.selected_block_type, crate::world::BlockType::Dirt, "🟫 Dirt");
            ui.selectable_value(&mut ui_state.selected_block_type, crate::world::BlockType::Grass, "🟢 Grass");
            ui.selectable_value(&mut ui_state.selected_block_type, crate::world::BlockType::Wood, "🪵 Wood");

            ui.separator();

            ui.label("Speed:");
            ui.add(egui::Slider::new(&mut ui_state.camera_speed, 10.0..=200.0));

            ui.checkbox(&mut ui_state.show_grid, "Show Grid");

            ui.label(format!(
                "Blocks: {}",
                world.blocks.iter().filter(|(_, &b)| b != crate::world::BlockType::Empty).count()
            ));

            ui.separator();
            ui.label("Controls: WASD Move | Space/E Up | Q Down | Shift (1.5x speed) | Scroll Jump | Right Click Look");
        });
    });

    egui::TopBottomPanel::top("top_right_info").show(contexts.ctx_mut(), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
            if let Ok(camera_transform) = camera_query.get_single() {
                let pos = camera_transform.translation;
                ui.label(format!("Pos: ({:.1}, {:.1}, {:.1})", pos.x, pos.y, pos.z));
            }

            ui.separator();

            if let Some((x, y, z)) = raycast_info.looking_at_pos {
                if let Some(block_type) = raycast_info.looking_at_block {
                    let block_emoji = match block_type {
                        crate::world::BlockType::Stone => "🪨",
                        crate::world::BlockType::Dirt => "🟫",
                        crate::world::BlockType::Grass => "🟢",
                        crate::world::BlockType::Wood => "🪵",
                        _ => "❓",
                    };
                    ui.label(format!("{}  X: {}  Y: {}  Z: {}", block_emoji, x, y, z));
                } else {
                    ui.label("No block looking at");
                }
            } else {
                ui.label("Looking at: Nothing");
            }
        });
    });
}
