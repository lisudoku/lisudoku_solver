use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, non_consecutive_common_peer_elimination::NonConsecutiveCommonPeerElimination}}, types::{Area, CellPosition, FixedNumber, SolutionStep, SudokuConstraints}};

#[test]
fn non_consecutive_common_peer_elimination_eliminates_candidates_2_separate_cells() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([
      FixedNumber::new(1, 8, 3), FixedNumber::new(5, 1, 3), FixedNumber::new(8, 2, 3),
    ])
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NonConsecutiveCommonPeerElimination.run(&solver);

  assert_eq!(steps.len(), 1);
  let step = steps.first().unwrap();
  assert_eq!(
    *step,
    SolutionStep::new(
      TechniqueKind::NonConsecutiveCommonPeerElimination,
      vec![CellPosition::new(0, 0), CellPosition::new(2, 0)],
      vec![2, 4],
      vec![Area::Region(0)],
      vec![CellPosition::new(1, 0)],
    ),
  );

  assert!(solver.state.candidates[1][0].contains(&2));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[1][0].contains(&2));
}

#[test]
fn non_consecutive_common_peer_elimination_eliminates_candidates_2_adjacent_cells() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([
      FixedNumber::new(0, 8, 3), FixedNumber::new(5, 1, 3), FixedNumber::new(8, 2, 3),
    ])
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NonConsecutiveCommonPeerElimination.run(&solver);

  assert_eq!(steps.len(), 1);
  let step = steps.first().unwrap();
  assert_eq!(
    *step,
    SolutionStep::new(
      TechniqueKind::NonConsecutiveCommonPeerElimination,
      vec![CellPosition::new(1, 0), CellPosition::new(2, 0)],
      vec![2, 4],
      vec![Area::Region(0)],
      vec![CellPosition::new(1, 0), CellPosition::new(2, 0)],
    ),
  );

  assert!(solver.state.candidates[1][0].contains(&2));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[1][0].contains(&2));
}

#[test]
fn non_consecutive_common_peer_elimination_eliminates_candidates_5_cells_plus_shape() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([
      FixedNumber::new(0, 0, 1), FixedNumber::new(0, 2, 3),
      FixedNumber::new(2, 0, 5), FixedNumber::new(2, 2, 7),
      FixedNumber::new(1, 7, 5), FixedNumber::new(1, 8, 7),
      FixedNumber::new(7, 1, 1), FixedNumber::new(8, 1, 3),
      FixedNumber::new(6, 0, 8), FixedNumber::new(0, 6, 8),
    ])
    .with_non_consecutive();
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());

  let steps = NonConsecutiveCommonPeerElimination.run(&solver);

  assert_eq!(steps.len(), 1);
  let step = steps.first().unwrap();
  assert_eq!(
    *step,
    SolutionStep::new(
      TechniqueKind::NonConsecutiveCommonPeerElimination,
      vec![
        CellPosition::new(0, 1), CellPosition::new(1, 0), CellPosition::new(1, 1),
        CellPosition::new(1, 2), CellPosition::new(2, 1),
      ],
      vec![8],
      vec![Area::Region(0)],
      vec![CellPosition::new(1, 1)],
    ),
  );

  assert!(solver.state.candidates[1][1].contains(&8));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[1][1].contains(&8));
}
