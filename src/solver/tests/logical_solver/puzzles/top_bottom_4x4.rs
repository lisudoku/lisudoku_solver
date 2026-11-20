use crate::{solver::logical::logical_solver::LogicalSolver, types::{FixedNumber, Grid, SolutionType, SudokuConstraints}};

#[test]
fn solves_top_bottom_4x4_puzzle() {
  let constraints = SudokuConstraints::new(4)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 4), FixedNumber::new(0, 3, 1),
        FixedNumber::new(3, 0, 1), FixedNumber::new(3, 3, 4),
      ]
    )
    .with_top_bottom();
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 4, 2, 3, 1 ],
      vec![ 3, 1, 4, 2 ],
      vec![ 2, 4, 1, 3 ],
      vec![ 1, 3, 2, 4 ],
    ])
  );
  insta::assert_yaml_snapshot!(result.steps);
}

#[test]
fn finds_no_solution_for_top_bottom_4x4() {
  let constraints = SudokuConstraints::new(4)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 1), FixedNumber::new(1, 2, 2),
      ]
    )
    .with_top_bottom();
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::None);
}
