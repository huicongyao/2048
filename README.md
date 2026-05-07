# 2048

A terminal-based 2048 game written in Rust.

## Requirements

- Rust 1.80+ (edition 2024)

## Quick Start

```
cargo run
```

## Controls

| Key | Action |
|-----|--------|
| W / Up | Move up |
| S / Down | Move down |
| A / Left | Move left |
| D / Right | Move right |
| Q | Quit |
| R | Restart (when game over) |

## Project Structure

```
src/
├── main.rs    — Game loop: input → step → render
├── board.rs  — Pure board logic (transforms, win/loss checks)
├── game.rs   — Game state management (score, tile spawning)
└── render.rs — Terminal UI (crossterm rendering + raw mode)
```

## How to Play

Use arrow keys or WASD to slide tiles. When two tiles with the same number collide, they merge into one (e.g., 2+2=4). After each move, a new tile (2 or 4) spawns. Reach the **2048** tile to win. The game ends when no valid moves remain.
