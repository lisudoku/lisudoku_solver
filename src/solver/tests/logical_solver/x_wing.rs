use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, x_wing::XWing}}, types::{Area, CellPosition, FixedNumber, SudokuConstraints}};

#[test]
fn x_wing_on_two_rows_eliminates_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(1, 0, 3),
        FixedNumber::new(1, 2, 4),
        FixedNumber::new(1, 3, 5),
        FixedNumber::new(1, 4, 6),
        FixedNumber::new(1, 5, 7),
        FixedNumber::new(1, 6, 8),
        FixedNumber::new(1, 7, 9),
        FixedNumber::new(6, 0, 4),
        FixedNumber::new(6, 2, 5),
        FixedNumber::new(6, 3, 6),
        FixedNumber::new(6, 4, 7),
        FixedNumber::new(6, 5, 8),
        FixedNumber::new(6, 6, 9),
        FixedNumber::new(6, 7, 1),
        FixedNumber::new(2, 4, 2),
        FixedNumber::new(5, 5, 2),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = XWing.run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::XWing);
  assert_eq!(step.areas, vec![
    Area::Row(1), Area::Row(6), Area::Column(1), Area::Column(8)
  ]);
  assert_eq!(step.cells, vec![
    CellPosition::new(1, 1),
    CellPosition::new(1, 8),
    CellPosition::new(6, 1),
    CellPosition::new(6, 8),
  ]);
  assert_eq!(step.values, vec![ 2 ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(0, 1), CellPosition::new(3, 1), CellPosition::new(4, 1),
    CellPosition::new(7, 1), CellPosition::new(8, 1), CellPosition::new(0, 8),
    CellPosition::new(3, 8), CellPosition::new(4, 8), CellPosition::new(7, 8),
    CellPosition::new(8, 8),
  ]);
  let initial_candidates = solver.state.candidates[8][8].clone();
  assert!(initial_candidates.contains(&2));
  assert_eq!(initial_candidates.len(), 7);

  solver.apply_step(&mut step);
  let final_candidates = &solver.state.candidates[8][8];
  assert!(!final_candidates.contains(&2));
  assert_eq!(final_candidates.len(), 6);
}

#[test]
fn x_wing_skips_row_with_three_candidate_cells() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(1, 0, 3),
        FixedNumber::new(1, 2, 4),
        FixedNumber::new(1, 3, 5),
        FixedNumber::new(1, 4, 6),
        FixedNumber::new(1, 5, 7),
        FixedNumber::new(1, 6, 8),
        FixedNumber::new(1, 7, 9),
        FixedNumber::new(6, 0, 4),
        FixedNumber::new(6, 2, 5),
        FixedNumber::new(6, 3, 6),
        FixedNumber::new(6, 4, 7),
        FixedNumber::new(6, 5, 8),
        FixedNumber::new(6, 6, 9),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = XWing.run(&solver);
  assert!(steps.is_empty());
}

#[test]
fn x_wing_on_two_columns_eliminates_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 2, 1),
        FixedNumber::new(1, 2, 2),
        FixedNumber::new(2, 2, 3),
        FixedNumber::new(3, 2, 4),
        FixedNumber::new(5, 2, 5),
        FixedNumber::new(7, 2, 6),
        FixedNumber::new(8, 2, 7),
        FixedNumber::new(0, 6, 2),
        FixedNumber::new(1, 6, 3),
        FixedNumber::new(2, 6, 4),
        FixedNumber::new(3, 6, 5),
        FixedNumber::new(5, 6, 6),
        FixedNumber::new(7, 6, 7),
        FixedNumber::new(8, 6, 8),
        FixedNumber::new(3, 4, 9),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = XWing.run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::XWing);
  assert_eq!(step.areas, vec![
    Area::Column(2), Area::Column(6), Area::Row(4), Area::Row(6)
  ]);
  assert_eq!(step.cells, vec![
    CellPosition::new(4, 2),
    CellPosition::new(6, 2),
    CellPosition::new(4, 6),
    CellPosition::new(6, 6),
  ]);
  assert_eq!(step.values, vec![ 9 ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(4, 0), CellPosition::new(4, 1),
    CellPosition::new(4, 7), CellPosition::new(4, 8),
    CellPosition::new(6, 0), CellPosition::new(6, 1), CellPosition::new(6, 3),
    CellPosition::new(6, 5), CellPosition::new(6, 7), CellPosition::new(6, 8),
  ]);
  let initial_candidates = solver.state.candidates[6][8].clone();
  assert!(initial_candidates.contains(&9));
  assert_eq!(initial_candidates.len(), 7);

  solver.apply_step(&mut step);
  let final_candidates = &solver.state.candidates[6][8];
  assert!(!final_candidates.contains(&9));
  assert_eq!(final_candidates.len(), 6);
}

#[test]
fn x_wing_skips_when_no_cells_to_eliminate() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(1, 0, 3),
        FixedNumber::new(1, 2, 4),
        FixedNumber::new(1, 3, 5),
        FixedNumber::new(1, 4, 6),
        FixedNumber::new(1, 5, 7),
        FixedNumber::new(1, 6, 8),
        FixedNumber::new(1, 7, 9),
        FixedNumber::new(6, 0, 4),
        FixedNumber::new(6, 2, 5),
        FixedNumber::new(6, 3, 6),
        FixedNumber::new(6, 4, 7),
        FixedNumber::new(6, 5, 8),
        FixedNumber::new(6, 6, 9),
        FixedNumber::new(6, 7, 1),
        FixedNumber::new(0, 1, 8),
        FixedNumber::new(2, 1, 9),
        FixedNumber::new(3, 2, 2),
        FixedNumber::new(7, 1, 6),
        FixedNumber::new(8, 1, 7),
        FixedNumber::new(0, 8, 4),
        FixedNumber::new(2, 8, 5),
        FixedNumber::new(4, 7, 2),
        FixedNumber::new(7, 8, 7),
        FixedNumber::new(8, 8, 6),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = XWing.run(&solver);
  assert!(steps.is_empty());
}

#[test]
fn x_wing_skips_if_the_4_cells_in_same_region() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(2, 3, 3),
        FixedNumber::new(2, 4, 4),
        FixedNumber::new(3, 2, 3),
        FixedNumber::new(4, 2, 4),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = XWing.run(&solver);
  assert!(steps.is_empty());
}
