# lisudoku_solver

Used by https://lisudoku.xyz to solve sudoku variant puzzles.

15 supported sudoku variants.

### Odd Even Count

A circled digit counts neighbours of the same parity, including diagonals.
For example, a circled 3 needs exactly three odd neighbours. A corner has
three neighbours, an edge has five and an interior cell has eight.

Pass zero-based circle positions in `oddEvenCountCells` (for example,
`[{"row":0,"col":0}]`) or use `with_odd_even_count_cells` in Rust.
The logical solver can use `OddEvenCountCandidateUpdate` after candidate
initialization.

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
