# lisudoku_solver

Used by https://lisudoku.xyz to solve sudoku variant puzzles.

## German Whispers and XV

- `with_german_whispers(lines)` takes ordered lists of cells. Successive
  digits must differ by at least half the grid size, rounded up (5 on a
  9×9 grid). The JSON field is `germanWhispers`.
- `with_xv(clues)` uses orthogonal neighbours. Each clue in the JSON array
  `xv` has `cell1`, `cell2` and `kind`. An `X` requires a sum of 10, a `V` a sum
  of 5. Use `with_xv_negative()` or set `xvNegative` to true to exclude both
  sums on unmarked orthogonal edges.

Cell coordinates use zero-based `row` and `col` fields.

## Contribute

Join the [discord server](https://discord.gg/SGV8TQVSeT).

## Running tests

All tests `cargo test -- --nocapture`

Individual test `cargo test solves_classic_6x6_puzzle -- --nocapture`

Manage test snapshots through `cargo insta review`

## Build wasm

`cargo run-script build`

It needs `cargo install wasm-pack --version 0.15.1 --locked --force` installed.

## Publish wasm

```
cd pkg
npm login
npm publish
```

## Profiling for performance optimization

`cargo install samply`

`cargo test solves_kropki_9x9_gp_2023_round_1_puzzle --no-run` => it prints the binary name

`samply record ./target/debug/deps/lisudoku_solver-37740d53752b58bd solves_kropki_9x9_gp_2023_round_1_puzzle --nocapture`
