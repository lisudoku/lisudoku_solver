# lisudoku_solver

Used by https://lisudoku.xyz to solve sudoku variant puzzles.

14 supported sudoku variants.

## Contribute

Join the [discord server](https://discord.gg/SGV8TQVSeT).

## Running tests

All tests `cargo test -- --nocapture`

Individual test `cargo test solves_classic_6x6_puzzle -- --nocapture`

Manage test snapshots through `cargo insta review`

## Top1465 benchmark

Run the default logical solver (including Nishio, without brute-force search) on
[Top1465](http://magictour.free.fr/top1465). Pass a local text file with one
81-character grid per line. Both dots and zeroes denote blanks.

~~~sh
cargo run --locked --release --example top1465 -- path/to/top1465
~~~

Only complete solutions preserving the givens and satisfying every row,
column and box count as solved. On the [1,465-puzzle input](https://github.com/ralli/sudoku/blob/master/data/top1465.txt)
the reference run solved **1,333/1,465 (90.99%) on d1257b6**.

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
