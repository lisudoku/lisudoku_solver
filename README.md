# lisudoku_solver

Used by https://lisudoku.xyz to solve sudoku variant puzzles.

15 supported sudoku variants.

For Disjoint Groups, use `SudokuConstraints::new(9).with_disjoint_groups()`
or `{"gridSize": 9, "disjointGroups": true}`. Cells in the same position
in each standard box (for example, all top-left cells) must contain distinct
digits. This works on 4×4, 6×6 and 9×9 grids and can be combined with extra regions.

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
