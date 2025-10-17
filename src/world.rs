use bevy::prelude::*;
use std::collections::HashMap;

pub const BLOCK_SIZE: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockType {
    Empty,
    Stone,
    Dirt,
    Grass,
    Wood,
}

impl BlockType {
    pub fn color(&self) -> Color {
        match self {
            BlockType::Empty => Color::rgba(0.0, 0.0, 0.0, 0.0),
            BlockType::Stone => Color::rgb(0.5, 0.5, 0.5),
            BlockType::Dirt => Color::rgb(0.6, 0.4, 0.2),
            BlockType::Grass => Color::rgb(0.2, 0.8, 0.2),
            BlockType::Wood => Color::rgb(0.6, 0.3, 0.1),
        }
    }
}

#[derive(Resource)]
pub struct World {
    pub blocks: HashMap<(i32, i32, i32), BlockType>,
}

impl Default for World {
    fn default() -> Self {
        let mut blocks = HashMap::new();
        for x in -15..=15 {
            for z in -15..=15 {
                blocks.insert((x, 0, z), BlockType::Grass);
            }
        }

        World { blocks }
    }
}

#[derive(Component)]
#[allow(dead_code)]
pub struct BlockEntity {
    pub position: (i32, i32, i32),
}

pub fn create_blocks_mesh(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let world = World::default();

    for (&(x, y, z), &block_type) in &world.blocks {
        if block_type == BlockType::Empty {
            continue;
        }

        let mesh = meshes.add(Mesh::from(shape::Cube { size: BLOCK_SIZE }));
        let material = materials.add(StandardMaterial {
            base_color: block_type.color(),
            ..default()
        });

        commands.spawn((
            PbrBundle {
                mesh,
                material,
                transform: Transform::from_xyz(
                    x as f32 * BLOCK_SIZE,
                    y as f32 * BLOCK_SIZE,
                    z as f32 * BLOCK_SIZE,
                ),
                ..default()
            },
            BlockEntity {
                position: (x, y, z),
            },
        ));
    }
}
