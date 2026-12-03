# Untitled Voxel Engine (UVE)

A voxel engine i built in rust using wgpu.

This project exists primarily as a way for me to learn rust and modern graphics programming from the ground up. Rather than using an existing game engine, I am building the core systems myself to better understand how real-time rendering works.

## What I'm Learning

This project focuses on developing an understanding of:

- rust and systems programming
- GPU communication
- Shader programming
- 3D mathematics
- Rendering pipelines
- Mesh generation
- Culling techniques
- Memory management
- Algorithm optimisation
- Multithreading

## Planned Features

### World Systems
- Chunk-based voxel worlds ✓
- Infinite terrain generation ✓
- Mouse block breaking and placement ✓
- Grass, dirt, and stone selection for placement (1–3) ✓
- Walking, jumping, voxel collisions, and F-toggle flight ✓
- World seed and block edits save on exit and load on startup ✓

### Rendering
- Chunk meshing ✓
- Face culling ✓
- Greedy meshing ✓
- F3 wireframe overlay for inspecting merged faces ✓
- Frustum culling ✓
- Basic Directional Lighting ✓
- Instanced rendering
- Ambient Occlusion

### Performance
- Multithreaded chunk generation
- Asynchronous mesh building
- Shared chunk snapshots to avoid deep copies in meshing workers ✓
- Player-proximity generation scheduling with remesh coalescing ✓
- Cached terrain heights shared across vertical chunk sections ✓
- Greedy meshing uses direct local voxel indexing ✓
- Further optimisation work
- Live FPS, frame-time, resident-chunk, generation, and meshing counters ✓

## Purpose

The goal of UVE is not just to create a voxel engine, but to understand the technology behind one. Each feature is implemented as a learning exercise, helping build knowledge of graphics programming, engine architecture, and rust development.

The current world is saved to `world.uve` in the working directory when the game closes, and loaded again at startup.

Use the number keys 1–3 to select grass, dirt, or stone for right-click placement.
