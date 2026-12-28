# lisudoku_solver

Used by https://lisudoku.xyz to solve sudoku variant puzzles.

15 supported sudoku variants.

For No Three In a Row, use `SudokuConstraints::new(9).with_no_three_in_a_row()`
in Rust or set `noThreeInARow: true` in the input object. Every three consecutive
cells in a row or column must contain both an odd digit and an even digit.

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
