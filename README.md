# 🎮 3D Voxel Editor

A fun, real-time 3D voxel editor built with Rust and Bevy. Place and remove blocks, look around, and watch your world come to life!

## Features

- 🎯 **Real-time Block Editing** - Left-click to place, middle-click to remove blocks
- 🎥 **Smooth Camera Controls** - WASD to move, right-click to look around
- 🚀 **Speed Boost** - Hold Shift for 1.5x speed, use scroll wheel to jump forward
- 👀 **Smart Raycasting** - Know exactly what block you're looking at
- 🎨 **Multiple Block Types** - Stone, Dirt, Grass, and Wood blocks
- 📊 **Live Stats** - Camera position and block count displayed in real-time

## Controls

| Key | Action |
|-----|--------|
| **WASD** | Move camera |
| **Space / E** | Move up |
| **Q** | Move down |
| **Shift** | Speed boost (1.5x) |
| **Scroll Wheel** | Jump forward |
| **Right Click + Move** | Look around |
| **Left Click** | Place block |
| **Middle Click** | Remove block |

## Building & Running

```bash
cargo run --release
```

## Requirements

- Rust 1.56+
- Bevy 0.12
- A GPU that supports WebGL2 / DirectX 12

## Tech Stack

- **Rust** - Systems language
- **Bevy** - Game engine & ECS framework
- **egui** - Immediate mode UI

Have fun building! 🚀
