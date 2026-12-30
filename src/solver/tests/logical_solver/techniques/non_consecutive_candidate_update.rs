use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, non_consecutive_candidate_update::NonConsecutiveCandidateUpdate}}, types::{CellPosition, FixedNumber, SolutionStep, SudokuConstraints}};

#[test]
fn non_consecutive_candidate_update_eliminates_candidates_2_values() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([
      FixedNumber::new(1, 2, 4), FixedNumber::new(2, 2, 5), FixedNumber::new(3, 2, 6),
      FixedNumber::new(4, 2, 7), FixedNumber::new(5, 2, 3), FixedNumber::new(6, 2, 8),
      FixedNumber::new(7, 2, 9),
    ])
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NonConsecutiveCandidateUpdate.run(&solver);

  assert_eq!(steps.len(), 1);
  let step = steps.first().unwrap();
  assert_eq!(
    *step,
    SolutionStep::new(
      TechniqueKind::NonConsecutiveCandidateUpdate,
      vec![CellPosition::new(0, 2)],
      vec![1, 2],
      vec![],
      vec![CellPosition::new(0, 3), CellPosition::new(0, 1)],
    ),
  );

  assert!(solver.state.candidates[0][3].contains(&2));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[0][3].contains(&2));
}

#[test]
fn non_consecutive_candidate_update_eliminates_candidates_3_values() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([
      FixedNumber::new(1, 2, 5), FixedNumber::new(2, 2, 4), FixedNumber::new(3, 2, 6),
      FixedNumber::new(4, 2, 7), FixedNumber::new(6, 2, 8), FixedNumber::new(7, 2, 9),
    ])
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NonConsecutiveCandidateUpdate.run(&solver);

  assert_eq!(steps.len(), 1);
  let step = steps.first().unwrap();
  assert_eq!(
    *step,
    SolutionStep::new(
      TechniqueKind::NonConsecutiveCandidateUpdate,
      vec![CellPosition::new(0, 2)],
      vec![2],
      vec![],
      vec![CellPosition::new(0, 3), CellPosition::new(0, 1)],
    ),
  );

  assert!(solver.state.candidates[0][3].contains(&2));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[0][3].contains(&2));
}
