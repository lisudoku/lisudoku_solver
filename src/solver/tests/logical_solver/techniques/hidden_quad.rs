use crate::{solver::{logical::{logical_solver::LogicalSolver, techniques::TechniqueKind}, types::CandidateSet}, types::{Area, CellPosition, Grid, SolutionStep, SudokuConstraints}};

const GRID: &str = "
  000050000
  000000020
  000120450
  004000000
  000000000
  001000000
  005000000
  000000000
  002000000
";

#[test]
fn hidden_quad_restricts_candidates_in_a_region() {
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid_string(GRID);
  let mut solver = LogicalSolver::new(constraints)
    .with_techniques([TechniqueKind::CandidateInitialization, TechniqueKind::HiddenQuad]);
  let result = solver.solve();

  assert_eq!(result.steps.len(), 2);
  assert_eq!(
    result.steps[1],
    SolutionStep::new(
      TechniqueKind::HiddenQuad,
      vec![CellPosition::new(0, 0), CellPosition::new(0, 1), CellPosition::new(1, 0), CellPosition::new(1, 1)],
      vec![1, 2, 4, 5],
      vec![Area::Region(0)],
      vec![],
    ),
  );
  for col in 0..2 {
    assert_eq!(solver.state.candidates[0][col], CandidateSet::from([1, 2, 4]));
    assert_eq!(solver.state.candidates[1][col], CandidateSet::from([1, 4, 5]));
  }
}

#[test]
fn hidden_quad_skips_four_values_in_five_cells() {
  let mut grid = Grid::from_string(GRID);
  grid[8][2] = 0; // 2 is now also possible in r1c3.
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid);
  let result = LogicalSolver::new(constraints)
    .with_techniques([TechniqueKind::CandidateInitialization, TechniqueKind::HiddenQuad])
    .solve();

  assert_eq!(result.steps.len(), 1);
  assert_eq!(result.steps[0].technique_kind, TechniqueKind::CandidateInitialization);
}
