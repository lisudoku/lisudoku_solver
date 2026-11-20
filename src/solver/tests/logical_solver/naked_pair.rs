use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, naked_set::NakedSet}}, types::{Area, CellPosition, FixedNumber, SolutionStep, SudokuConstraints}};

#[test]
fn naked_pair_eliminates_pair_values_from_peers() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 1),
        FixedNumber::new(0, 1, 2),
        FixedNumber::new(0, 2, 3),
        FixedNumber::new(2, 0, 7),
        FixedNumber::new(2, 1, 8),
        FixedNumber::new(2, 2, 9),
        FixedNumber::new(5, 0, 6),
        FixedNumber::new(6, 2, 6),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NakedSet::new(2).run(&solver);
  assert!(!steps.is_empty());
  let mut step = steps.first().unwrap();
  assert_eq!(
    *step,
    SolutionStep::new(
      TechniqueKind::NakedPair,
      vec![CellPosition::new(1, 0), CellPosition::new(1, 2)],
      vec![4, 5],
      vec![Area::Region(0)],
      vec![CellPosition::new(1, 1)],
    ),
  );
  let initial_candidates = solver.state.candidates[1][1].clone();

  solver.apply_step(&mut step);
  let final_candidates = &solver.state.candidates[1][1];
  assert_eq!(final_candidates.len(), initial_candidates.len() - 2);
}

#[test]
fn naked_pair_skips_when_no_peer_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 0, 1),
        FixedNumber::new(0, 1, 2),
        FixedNumber::new(0, 2, 3),
        FixedNumber::new(0, 7, 4),
        FixedNumber::new(0, 8, 5),
        FixedNumber::new(1, 0, 6),
        FixedNumber::new(2, 0, 7),
        FixedNumber::new(2, 1, 8),
        FixedNumber::new(2, 2, 9),
        FixedNumber::new(2, 4, 4),
        FixedNumber::new(2, 5, 5),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NakedSet::new(2).run(&solver);
  assert!(steps.is_empty());
}
