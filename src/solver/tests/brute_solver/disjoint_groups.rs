use crate::{solver::brute::BruteSolver, types::{Grid, SudokuConstraints}};

// Both puzzles from https://github.com/lisudoku/lisudoku_solver/issues/93
#[test]
fn disjoint_groups_6x6_has_a_unique_solution() {
  let constraints = SudokuConstraints::new(6)
    .with_fixed_numbers_grid_string("
      040050
      006200
      003100
      000000
      000000
      050060
    ")
    .with_disjoint_groups();
  let solution = Grid::from_string("
    241356
    536214
    463125
    125643
    614532
    352461
  ");

  let result = BruteSolver::new(constraints.clone()).solve();
  assert_eq!(result.solution_count, 1);
  assert_eq!(result.solution, Some(solution));

  let classic = BruteSolver::new(constraints.unset_disjoint_groups()).solve();
  assert!(classic.solution_count > 1);
}

#[test]
fn disjoint_groups_9x9_has_a_unique_solution_with_logic() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      709040080
      010000030
      004000600
      000506000
      200000005
      000708000
      003000900
      040000020
      050030806
    ")
    .with_disjoint_groups();
  let solution = Grid::from_string("
    739645182
    618972534
    524381679
    397526418
    281493765
    465718293
    873264951
    146859327
    952137846
  ");

  let result = BruteSolver::new(constraints).with_logic().solve();
  assert_eq!(result.solution_count, 1);
  assert_eq!(result.solution, Some(solution));
}

#[test]
fn disjoint_groups_reject_conflicting_givens() {
  // A complete classic grid, but the two diagonally opposite boxes start with 1.
  let constraints = SudokuConstraints::new(4)
    .with_fixed_numbers_grid_string("1234 3421 4312 2143")
    .with_disjoint_groups();

  assert_eq!(BruteSolver::new(constraints.clone()).solve().solution_count, 0);
  assert_eq!(BruteSolver::new(constraints).with_logic().solve().solution_count, 0);
}
