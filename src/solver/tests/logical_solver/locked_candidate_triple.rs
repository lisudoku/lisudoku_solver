use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, locked_candidate_set::LockedCandidateSet}}, types::{Area, CellPosition, FixedNumber, SudokuConstraints}};

#[test]
fn locked_candidate_triple_eliminates_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 4),
        FixedNumber::new(0, 1, 5),
        FixedNumber::new(0, 2, 6),
        FixedNumber::new(1, 3, 1),
        FixedNumber::new(8, 8, 1),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = LockedCandidateSet::new(3).run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::LockedCandidateTriple);
  assert_eq!(step.areas, vec![ Area::Region(0), Area::Row(2) ]);
  assert_eq!(step.cells, vec![
    CellPosition::new(2, 0), CellPosition::new(2, 1), CellPosition::new(2, 2),
  ]);
  assert_eq!(step.values, vec![ 1 ]);
  assert_eq!(step.affected_cells, vec![
    CellPosition::new(2, 6), CellPosition::new(2, 7),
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
fn locked_candidate_triple_skips_when_no_eliminations() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 4),
        FixedNumber::new(0, 1, 5),
        FixedNumber::new(0, 2, 6),
        FixedNumber::new(0, 6, 1),
        FixedNumber::new(1, 3, 1),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = LockedCandidateSet::new(3).run(&solver);
  assert!(steps.is_empty());
}
