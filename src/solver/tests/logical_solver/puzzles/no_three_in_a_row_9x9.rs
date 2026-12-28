use crate::solver::logical::logical_solver::LogicalSolver;
use crate::types::{Grid, SolutionType, SudokuConstraints};

const SOLUTION: &str = "
  241987653
  536412879
  798365124
  487659231
  312874596
  965123748
  859236417
  174598362
  623741985
";

#[test]
fn solves_no_three_in_a_row_9x9() {
  let constraints = SudokuConstraints::new(9)
    .with_no_three_in_a_row()
    .with_fixed_numbers_grid_string("
      200007653
      000400800
      798300004
      007600030
      012870500
      000003700
      059206017
      070500300
      623741905
    ");
  let result = LogicalSolver::new(constraints).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(result.solution.unwrap(), Grid::from_string(SOLUTION));
}

#[test]
fn performance_mode_checks_complete_and_one_step_grids() {
  // Swapping these rows keeps the classic solution valid but puts 7, 5, 9 in column 6.
  let mut grid = Grid::from_string(SOLUTION);
  grid.swap(0, 1);
  for first_digit in [5, 0] {
    grid[0][0] = first_digit;
    let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid).with_no_three_in_a_row();
    let result = LogicalSolver::new(constraints).with_performance_mode().solve();
    assert_eq!(result.solution_type, SolutionType::None);
  }
}
