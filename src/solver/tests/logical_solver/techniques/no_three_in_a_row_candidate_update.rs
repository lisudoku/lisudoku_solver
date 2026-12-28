use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, no_three_in_a_row_candidate_update::NoThreeInARowCandidateUpdate};
use crate::solver::types::CandidateSet;
use crate::types::{Area, CellPosition, SolutionType, SudokuConstraints};

#[test]
fn propagates_parity_from_a_row_to_a_column_without_placing_digits() {
  let cells = [0, 1, 2].map(|col| CellPosition::new(0, col));
  let constraints = SudokuConstraints::new(6)
    .with_no_three_in_a_row()
    .with_odd_cells([cells[0], cells[2]])
    .with_even_cells([CellPosition::new(1, 1)]);
  let mut solver = LogicalSolver::new(constraints);
  let update = NoThreeInARowCandidateUpdate;
  assert!(update.run(&solver).is_empty());
  solver.apply_steps(&CandidateInitialization.run(&solver));

  let steps = update.run(&solver);
  assert_eq!(steps.len(), 1);
  assert_eq!(steps[0].technique_kind, TechniqueKind::NoThreeInARowCandidateUpdate);
  assert_eq!(steps[0].areas, vec![Area::Adhoc(cells.to_vec())]);
  assert_eq!(steps[0].affected_cells, vec![cells[1]]);
  assert_eq!(steps[0].values, vec![1, 3, 5]);
  solver.apply_steps(&steps);
  assert_eq!(solver.state.candidates[0][1], CandidateSet::from([2, 4, 6]));

  let steps = update.run(&solver);
  assert_eq!(steps.len(), 1);
  assert_eq!(steps[0].affected_cells, vec![CellPosition::new(2, 1)]);
  assert_eq!(steps[0].values, vec![2, 4, 6]);
  solver.apply_steps(&steps);
  assert_eq!(solver.state.candidates[2][1], CandidateSet::from([1, 3, 5]));
  assert!(update.run(&solver).is_empty());
}

#[test]
fn detects_a_contradiction_when_only_one_parity_is_possible() {
  let constraints = SudokuConstraints::new(9)
    .with_no_three_in_a_row()
    .with_even_cells([0, 1, 2].map(|row| CellPosition::new(row, 0)));
  let result = LogicalSolver::new(constraints).solve();
  assert_eq!(result.solution_type, SolutionType::None);
  assert!(result.steps.is_empty());
}
