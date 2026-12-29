# lisudoku_solver

Used by https://lisudoku.xyz to solve sudoku variant puzzles.

14 supported sudoku variants.

## Contribute

Join the [discord server](https://discord.gg/SGV8TQVSeT).

## Kropki and nonconsecutive puzzles

Use `with_kropki_negatives(consecutive, double)` to choose which relationships
are forbidden on unmarked orthogonal edges. For JSON input, set
`kropkiNegativeConsecutive` and `kropkiNegativeDouble` independently. An
omitted flag inherits `kropkiNegative`, which defaults to false. Printed dots
still enforce their own rule.

Without dots, `with_nonconsecutive()` forbids a difference of one between
orthogonal neighbours. For diagonal neighbours, enable
`with_diagonal_nonconsecutive()` or set `diagonalNonconsecutive` to true.
The two options can be combined.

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
