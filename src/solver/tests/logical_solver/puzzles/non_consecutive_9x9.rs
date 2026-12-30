use crate::{solver::logical::logical_solver::LogicalSolver, types::{FixedNumber, Grid, SolutionType, SudokuConstraints}};

// https://gp.worldpuzzle.org/sites/default/files/Puzzles/2026/2026_SudokuRound2.pdf
#[test]
fn solves_non_consecutive_9x9_gp_2026_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(1, 2, 3), FixedNumber::new(1, 3, 7), FixedNumber::new(2, 2, 9),
        FixedNumber::new(2, 3, 4), FixedNumber::new(2, 6, 7), FixedNumber::new(2, 7, 3),
        FixedNumber::new(3, 6, 5), FixedNumber::new(3, 7, 1), FixedNumber::new(4, 4, 7),
        FixedNumber::new(5, 1, 9), FixedNumber::new(5, 2, 4), FixedNumber::new(6, 1, 7),
        FixedNumber::new(6, 2, 2), FixedNumber::new(6, 5, 4), FixedNumber::new(6, 6, 9),
        FixedNumber::new(7, 5, 7), FixedNumber::new(7, 6, 3),
      ]
    )
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid::from_string("
      726138495
      483795162
      159462738
      837249516
      261573849
      594816273
      372684951
      615927384
      948351627
    ")
  );
  insta::assert_yaml_snapshot!(result.steps);
}

// https://www.ukpuzzles.org/contests.php?contestid=69
#[test]
fn solves_non_consecutive_9x9_uk_championship_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      000000000
      030400010
      000070000
      000502030
      005000100
      020301000
      000010000
      010008070
      000000000
    ")
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid::from_string("
      152683749
      837429516
      469175283
      641592837
      395847162
      728361495
      573914628
      916258374
      284736951
    ")
  );
  insta::assert_yaml_snapshot!(result.steps);
}

// https://gp.worldpuzzle.org/sites/default/files/Puzzles/2025/2025_SudokuRound1.pdf
#[test]
fn solves_non_consecutive_9x9_gp_2025_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      000000000
      062900000
      000600000
      083109260
      040006000
      027304150
      000000090
      000003720
      000000000
    ")
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid::from_string("
      935742618
      462918375
      718635942
      583179264
      149526837
      627384159
      274861593
      851493726
      396257481
    ")
  );
  insta::assert_yaml_snapshot!(result.steps);
}
