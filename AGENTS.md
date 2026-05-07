# PROJECT KNOWLEDGE BASE

**Generated:** 2026-05-08
**Commit:** bd0d7b2
**Branch:** master

## OVERVIEW
Terminal-based 2048 game. Rust edition 2024, crossterm for TUI rendering, rand for tile spawning. ~500 lines total.

## STRUCTURE
```
./
├── Cargo.toml         # deps: crossterm 0.29.0, rand 0.10.1, edition 2024
├── src/
│   ├── main.rs        # Game loop: input → step → render, raw mode init/restore
│   ├── board.rs       # Pure functions: slide_row_left, transpose, reverse_row, apply_move, check_win, check_game_over
│   ├── game.rs        # Game struct: board state, score, win tracking, tile spawning, step(), reset()
│   └── render.rs      # Crossterm rendering: tile colors, cell formatting, alternate screen
└── target/            # Build artifacts (gitignored)
```

## WHERE TO LOOK
| Task | Location | Notes |
|------|----------|-------|
| Change controls | main.rs L41-46 | KeyCode matching for WASD/arrows/Q/R |
| Modify tile spawning logic | game.rs L62-71 | 90% chance 2, 10% chance 4 via rand |
| Change board size | board.rs L1 | `SIZE: usize = 4` — also affects render cell widths |
| Add new direction | board.rs L6-11 (Direction enum) + L76-122 (apply_move) | Four-branch match, each handles Left/Right/Up/Down |
| Change win condition | board.rs L125-129 | `check_win` checks for `WIN_VALUE` (2048) tile |
| Game over logic | board.rs L131-151 | No empty cells AND no adjacent merges possible |
| Tile colors | render.rs L23-86 | `tile_color()` maps value → RGB; text color at L88-102 |
| Terminal init/cleanup | render.rs L11-20 | raw mode + alternate screen on, reverse off |

## CODE MAP
| Symbol | Kind | File | Role |
|--------|------|------|------|
| `Direction` | enum | board.rs:6 | Up/Down/Left/Right |
| `Board` | type alias | board.rs:4 | `[[Option<u32>; SIZE]; SIZE]` |
| `slide_row_left` | fn | board.rs:13 | Core merge logic — compress + merge + re-compress |
| `reverse_row` | fn | board.rs:47 | Reverse a row (needed for Right/Down moves) |
| `transpose` | fn | board.rs:55 | Transpose board (needed for Up/Down moves) |
| `apply_move` | fn | board.rs:76 | Reduce all directions to slide_row_left via reverse/transpose |
| `Game` | struct | game.rs:5 | board, score, has_won — owns all mutable state |
| `Game::step` | method | game.rs:31 | Apply move → spawn tile → check win — returns bool (changed?) |
| `Game::spawn_tile` | method | game.rs:62 | Collect empty cells, pick random, place 2 (90%) or 4 (10%) |
| `render` | fn | render.rs:112 | Draw board grid, score, win/loss messages via crossterm queue! |

## CONVENTIONS
- **Pure transforms**: board.rs functions take `&Board`, return `(Board, u32)` — no mutation, no side effects
- **Game owns state**: `game.rs` wraps board + score + win flag, all state mutations through methods
- **Render only reads**: `render.rs` takes `&Game`, reads via accessor methods, never mutates
- **Crossterm `queue!`**: All rendering uses `queue!` + `stdout.flush()` (not `execute!`) for batched writes
- **Alternate screen**: Uses crossterm alternate screen (not in-place terminal updates)
- **No unsafe**, no `unwrap()` in production paths — uses pattern matching and `Option`
- **No tests, no CI** — single-commit hobby project

## UNIQUE STYLES
- **All directions reduced to Left**: `apply_move` handles all 4 directions by applying `reverse_row` and/or `transpose` before/after `slide_row_left` — the merge logic only exists once
- **Compress-merge-compress pattern**: `slide_row_left` does compress → merge adjacent equals → re-compress gaps
- **`mut rng` from `rand::rng()`**: Uses rand 0.10's `RngExt` trait (not `thread_rng()`)

## COMMANDS
```bash
cargo run          # Build + run (debug)
cargo build        # Build only
cargo build --release  # Optimized build
```

## NOTES
- LSP unavailable — rust-analyzer not installed in toolchain (`rustup component add rust-analyzer` to fix)
- `edition = "2024"` requires Rust 1.85+ (README says 1.80+ but edition 2024 needs 1.85+)
- Win state: `has_won` flag set once; player can continue playing after reaching 2048. Press Q to quit.
- Game over overrides win display — both messages can show simultaneously (won but no moves left)
