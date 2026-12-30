use crate::{solver::brute::BruteSolver, types::{SudokuConstraints}};
use ntest::timeout;

fn non_consecutive_9x9_empty() -> SudokuConstraints {
  SudokuConstraints::new(9).with_non_consecutive()
}

#[test]
#[timeout(1_000)]
fn brute_solver_without_logic_finds_multiple_solutions_in_empty_non_consecutive_9x9() {
  let constraints = non_consecutive_9x9_empty();
  let mut solver = BruteSolver::new(constraints);
  let result = solver.solve();
  dbg!(&result.solution);
  assert_eq!(result.solution_count, 2);
}

#[test]
#[timeout(1_000)]
fn brute_solver_with_logic_finds_multiple_solutions_in_empty_non_consecutive_9x9() {
  let constraints = non_consecutive_9x9_empty();
  let mut solver = BruteSolver::new(constraints).with_logic();
  let result = solver.solve();
  assert_eq!(result.solution_count, 2);
}
