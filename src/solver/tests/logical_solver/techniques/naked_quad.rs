use crate::{solver::{logical::{logical_solver::LogicalSolver, techniques::TechniqueKind}, types::CandidateSet}, types::{Area, CellPosition, Grid, SolutionStep, SudokuConstraints}};

const GRID: &str = "
  000000000
  000780023
  000123050
  000060001
  000000000
  000000007
  000000000
  000000000
  000040008
";

#[test]
fn naked_quad_eliminates_values_from_row_peers() {
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid_string(GRID);
  let mut solver = LogicalSolver::new(constraints)
    .with_techniques([TechniqueKind::CandidateInitialization, TechniqueKind::NakedQuad]);
  let result = solver.solve();

  assert_eq!(result.steps.len(), 2);
  assert_eq!(
    result.steps[1],
    SolutionStep::new(
      TechniqueKind::NakedQuad,
      vec![CellPosition::new(0, 3), CellPosition::new(0, 4), CellPosition::new(0, 5), CellPosition::new(0, 8)],
      vec![4, 5, 6, 9],
      vec![Area::Row(0)],
      vec![
        CellPosition::new(0, 0), CellPosition::new(0, 1), CellPosition::new(0, 2),
        CellPosition::new(0, 6), CellPosition::new(0, 7),
      ],
    ),
  );
  assert_eq!(solver.state.candidates[0][0], CandidateSet::from([1, 2, 3, 7, 8]));
  assert_eq!(solver.state.candidates[0][6], CandidateSet::from([1, 7, 8]));
  assert_eq!(solver.state.candidates[0][4], CandidateSet::from([5, 9]));
}

#[test]
fn naked_quad_skips_four_cells_with_five_candidates() {
  let mut grid = Grid::from_string(GRID);
  grid[8][8] = 0; // 8 is now also possible in r1c9.
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid);
  let result = LogicalSolver::new(constraints)
    .with_techniques([TechniqueKind::CandidateInitialization, TechniqueKind::NakedQuad])
    .solve();

  assert_eq!(result.steps.len(), 1);
  assert_eq!(result.steps[0].technique_kind, TechniqueKind::CandidateInitialization);
}
