use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{
  TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization,
  swordfish::Swordfish, x_wing::XWing,
};
use crate::types::{Area, CellPosition, Grid, SudokuConstraints};

const ROW_PUZZLE: &str = "
  120006009
  000709020
  000020050
  204500000
  060891004
  890230067
  340008002
  078002040
  912000678
";

const COLUMN_PUZZLE: &str = "
  040000360
  058000001
  060001500
  001082603
  002603710
  090010805
  010025000
  805006100
  936040058
";

#[test]
fn swordfish_on_rows_eliminates_only_the_target_candidates() {
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid_string(ROW_PUZZLE);
  let mut solver = LogicalSolver::new(constraints)
    .with_techniques([TechniqueKind::CandidateInitialization, TechniqueKind::Swordfish]);
  let result = solver.solve();
  assert_eq!(result.steps.len(), 2);
  let step = &result.steps[1];
  assert_eq!(step.technique_kind, TechniqueKind::Swordfish);
  assert_eq!(step.values, vec![5]);
  assert_eq!(step.areas, vec![
    Area::Row(0), Area::Row(5), Area::Row(6),
    Area::Column(2), Area::Column(4), Area::Column(6),
  ]);
  assert_eq!(step.cells, vec![
    CellPosition::new(0, 2), CellPosition::new(0, 4),
    CellPosition::new(5, 2), CellPosition::new(5, 6),
    CellPosition::new(6, 2), CellPosition::new(6, 4), CellPosition::new(6, 6),
  ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(1, 2), CellPosition::new(4, 2),
    CellPosition::new(1, 4), CellPosition::new(7, 4), CellPosition::new(8, 4),
    CellPosition::new(4, 6), CellPosition::new(7, 6),
  ]);

  let initial = result.steps[0].candidates.as_ref().unwrap();
  for cell in solver.state.all_empty_cells() {
    let mut expected = initial[cell.row][cell.col].clone();
    if step.affected_cells.contains(&cell) {
      assert!(expected.contains(&5));
      expected.retain(|&value| value != 5);
    }
    assert_eq!(solver.state.candidates[cell.row][cell.col].into_iter().collect::<Vec<_>>(), expected);
  }
}

#[test]
fn swordfish_on_columns_handles_six_intersections() {
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid_string(COLUMN_PUZZLE);
  let mut solver = LogicalSolver::new(constraints);
  assert!(Swordfish.run(&solver).is_empty());
  solver.apply_steps(&CandidateInitialization.run(&solver));

  let steps = Swordfish.run(&solver);
  assert_eq!(steps.len(), 1);
  let step = &steps[0];
  assert_eq!(step.values, vec![4]);
  assert_eq!(step.areas, vec![
    Area::Column(2), Area::Column(5), Area::Column(6),
    Area::Row(1), Area::Row(5), Area::Row(6),
  ]);
  assert_eq!(step.cells, vec![
    CellPosition::new(5, 2), CellPosition::new(6, 2),
    CellPosition::new(1, 5), CellPosition::new(5, 5),
    CellPosition::new(1, 6), CellPosition::new(6, 6),
  ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(1, 3), CellPosition::new(1, 7),
    CellPosition::new(5, 0), CellPosition::new(5, 3), CellPosition::new(5, 7),
    CellPosition::new(6, 0), CellPosition::new(6, 7), CellPosition::new(6, 8),
  ]);
  solver.apply_step(step);
  assert!(Swordfish.run(&solver).is_empty());
}

#[test]
fn swordfish_skips_candidates_spanning_four_rows() {
  // Removing the given 2 at r5c3 adds a fourth possible row for 4 in columns 3, 6 and 7.
  let mut grid = Grid::from_string(COLUMN_PUZZLE);
  grid[4][2] = 0;
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid);
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_steps(&CandidateInitialization.run(&solver));
  assert!(solver.state.candidates[4][2].contains(&4));
  assert!(Swordfish.run(&solver).is_empty());
}

#[test]
fn swordfish_skips_an_x_wing_with_an_extra_line() {
  let mut grid = Grid::from_string(ROW_PUZZLE);
  grid[6][2] = 5;
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid);
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_steps(&CandidateInitialization.run(&solver));
  // Columns 3 and 9 already form an X-Wing for 6. Column 1 adds a lone intersection.
  assert!(!XWing.run(&solver).is_empty());
  assert!(Swordfish.run(&solver).is_empty());
}
