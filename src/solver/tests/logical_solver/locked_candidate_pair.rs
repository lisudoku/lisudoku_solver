use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, locked_candidate_set::LockedCandidateSet}}, types::{Area, CellPosition, FixedNumber, SudokuConstraints}};

#[test]
fn locked_candidate_pair_eliminates_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 4),
        FixedNumber::new(0, 1, 5),
        FixedNumber::new(0, 2, 6),
        FixedNumber::new(1, 3, 1),
        FixedNumber::new(3, 0, 1),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = LockedCandidateSet::new(2).run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::LockedCandidatePair);
  assert_eq!(step.areas, vec![ Area::Region(0), Area::Row(2) ]);
  assert_eq!(step.cells, vec![ CellPosition::new(2, 1), CellPosition::new(2, 2) ]);
  assert_eq!(step.values, vec![ 1 ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(2, 6), CellPosition::new(2, 7), CellPosition::new(2, 8),
  ]);
  let initial_candidates = solver.state.candidates[2][6].clone();
  assert!(initial_candidates.contains(&1));
  assert_eq!(initial_candidates.len(), 9);

  solver.apply_step(&mut step);
  let final_candidates = &solver.state.candidates[2][6];
  assert!(!final_candidates.contains(&1));
  assert_eq!(final_candidates.len(), 8);
}

#[test]
fn locked_candidate_pair_skips_when_no_eliminations() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 4),
        FixedNumber::new(0, 1, 5),
        FixedNumber::new(0, 2, 6),
        FixedNumber::new(0, 6, 1),
        FixedNumber::new(1, 3, 1),
        FixedNumber::new(3, 0, 1),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = LockedCandidateSet::new(2).run(&solver);
  assert!(steps.is_empty());
}

#[test]
fn locked_candidate_pair_eliminates_on_primary_diagonal() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 1, 2),
        FixedNumber::new(0, 2, 4),
        FixedNumber::new(1, 2, 5),
        FixedNumber::new(2, 1, 3),
        FixedNumber::new(3, 0, 1),
      ]
    )
    .with_primary_diagonal();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = LockedCandidateSet::new(2).run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::LockedCandidatePair);
  assert_eq!(step.areas, vec![ Area::Region(0), Area::PrimaryDiagonal ]);
  assert_eq!(step.cells, vec![ CellPosition::new(1, 1), CellPosition::new(2, 2) ]);
  assert_eq!(step.values, vec![ 1 ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(4, 4), CellPosition::new(5, 5),
    CellPosition::new(6, 6), CellPosition::new(7, 7), CellPosition::new(8, 8),
  ]);
  let initial_candidates_1 = solver.state.candidates[4][4].clone();
  assert!(initial_candidates_1.contains(&1));
  assert_eq!(initial_candidates_1.len(), 9);
  let initial_candidates_2 = solver.state.candidates[8][8].clone();
  assert!(initial_candidates_2.contains(&1));
  assert_eq!(initial_candidates_2.len(), 9);

  solver.apply_step(&mut step);
  let final_candidates_1 = &solver.state.candidates[4][4];
  assert!(!final_candidates_1.contains(&1));
  assert_eq!(final_candidates_1.len(), 8);
  let final_candidates_2 = &solver.state.candidates[8][8];
  assert!(!final_candidates_2.contains(&1));
  assert_eq!(final_candidates_2.len(), 8);
}

#[test]
fn locked_candidate_pair_eliminates_on_secondary_diagonal() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 6, 4),
        FixedNumber::new(0, 7, 2),
        FixedNumber::new(1, 6, 5),
        FixedNumber::new(2, 7, 3),
        FixedNumber::new(3, 8, 1),
      ]
    )
    .with_secondary_diagonal();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = LockedCandidateSet::new(2).run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::LockedCandidatePair);
  assert_eq!(step.areas, vec![ Area::Region(2), Area::SecondaryDiagonal ]);
  assert_eq!(step.cells, vec![ CellPosition::new(1, 7), CellPosition::new(2, 6) ]);
  assert_eq!(step.values, vec![ 1 ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(4, 4), CellPosition::new(5, 3),
    CellPosition::new(6, 2), CellPosition::new(7, 1), CellPosition::new(8, 0),
  ]);
  let initial_candidates_1 = solver.state.candidates[4][4].clone();
  assert!(initial_candidates_1.contains(&1));
  assert_eq!(initial_candidates_1.len(), 9);
  let initial_candidates_2 = solver.state.candidates[8][0].clone();
  assert!(initial_candidates_2.contains(&1));
  assert_eq!(initial_candidates_2.len(), 9);

  solver.apply_step(&mut step);
  let final_candidates_1 = &solver.state.candidates[4][4];
  assert!(!final_candidates_1.contains(&1));
  assert_eq!(final_candidates_1.len(), 8);
  let final_candidates_2 = &solver.state.candidates[8][0];
  assert!(!final_candidates_2.contains(&1));
  assert_eq!(final_candidates_2.len(), 8);
}
