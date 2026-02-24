# Maze Press

![A 24 by 9 maze with a dot in one corner and a square in the other](puzzle.svg)

How many times do you have to choose a direction on the way from the dot to the square? In [this puzzle](puzzle.svg), there are nine decisions on the correct route. The [answer](print.svg) takes 103 steps.

## Bring four mazes to the table

[Play the four-sheet booklet](https://vhursevich.github.io/maze-press/), save [the standalone HTML](docs/index.html) for later or make a fresh booklet with Rust.

```sh
cargo run --release --locked -- 14 16 999 --frontier --book 4 > club-night.html
```

- **On screen** click the next cell or focus the maze and use arrow keys. Backtracking erases the last line. Each sheet keeps its own pencil marks until you reload it.
- **On paper** print the file from your browser. The pencil marks and controls disappear. Each puzzle gets its own page, followed by compact answer keys. The included sample fits on five A4 pages in Chromium with page headers and footers off.

There are no network requests. The static puzzles and answers also work with JavaScript disabled. Booklets use 1–36 puzzles, each side 2–80 cells, up to 60,000 cells in total. Small grids are easier to tap on a phone.

## Two ways to carve a grid

```sh
cargo run --quiet -- 24 9 42 > puzzle.svg
cargo run --quiet -- 24 9 42 --solve > answer.svg
cargo run --quiet -- 24 9 42 --stats
cargo run --quiet -- 24 9 42 --frontier --stats
```

| Seed 42, 24 × 9 | Moves | Turns | Choices | Dead ends | Deepest branch |
|---|---:|---:|---:|---:|---:|
| Depth first | 103 | 62 | 9 | 22 | 25 |
| Frontier | 35 | 17 | 18 | 63 | 19 |

Depth-first search keeps extending a corridor until it runs out of space. The frontier method samples edges from the growing region and discards any edge whose other end has already joined. Both attach each new cell through exactly one edge, so every pair of cells has a unique path. Neither produces a uniform sample of spanning trees.

**Choices** counts cells on the answer path with multiple onward passages, including the entrance and excluding the finish. Dead ends exclude both markers. To find the deepest branch, a breadth-first search starts at all cells on the answer route and measures the furthest reachable cell in steps off that route.

A book tries consecutive 64-bit seeds, wrapping at the maximum. Repeated layouts are skipped. The search stops after 16 attempts per requested sheet on average and fails if there are too few unique puzzles. Sheets are sorted by choices, then depth, then moves. The seed printed on each page lets you reproduce its individual SVG. These measurements describe the layout. They do not predict solving time.

Single SVGs and `--stats` take columns and rows from 1 to 300 and an unsigned 64-bit seed. Use `--frontier` with any output mode. Run `cargo test --locked` to check both carving algorithms, scoring on hand-built trees, the sample booklet and invalid arguments. CI also compares both sample SVGs byte by byte.
