# Maze Press

Generate a maze for paper, then print the answer key from the same seed.

![A blue maze with an amber solution from the green dot to the red dot](print.svg)

## Make a pair

```sh
cargo run --release -- 42 17 42 > puzzle.svg
cargo run --release -- 42 17 42 --solve > answer.svg
cargo test
```

Open either file in a browser. Start at the mint dot and finish at the coral dot. Set the first two arguments to the column and row counts (1–300), then choose an unsigned 64-bit seed. Change just the seed for another layout.

## Why one solution?

The carver starts in the upper left and runs a randomized depth-first search. Every cell joins through exactly one existing neighbor. A second connection would introduce a cycle. The parent array doubles as a route index, so tracing back from the bottom right takes time proportional to the answer length.

The generator uses an explicit stack and a deterministic SplitMix64 sequence. Work and memory both scale with the number of cells. Long, winding corridors are characteristic of this traversal. It does not sample spanning trees uniformly.
