use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, xyz_wing::XYZWing};
use crate::solver::types::CandidateSet;
use crate::types::{CellPosition, Grid, SolutionType, SudokuConstraints};

fn wing() -> LogicalSolver {
  let mut solver = LogicalSolver::new(SudokuConstraints::new(9));
  solver.apply_step(&CandidateInitialization.run(&solver)[0]);
  solver.state.candidates[0][0] = CandidateSet::from([1, 2, 4]);
  solver.state.candidates[0][4] = CandidateSet::from([1, 2]);
  solver.state.candidates[1][1] = CandidateSet::from([1, 4]);
  solver
}

#[test]
fn xyz_wing_removes_only_the_shared_digit_from_common_peers() {
  let mut solver = wing();
  let steps = XYZWing.run(&solver);
  assert_eq!(steps.len(), 1);
  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::XYZWing);
  assert_eq!(step.cells, vec![
    CellPosition::new(0, 0), CellPosition::new(0, 4), CellPosition::new(1, 1),
  ]);
  assert_eq!(step.values, vec![2, 4, 1]);
  assert_eq!(step.affected_cells, vec![CellPosition::new(0, 1), CellPosition::new(0, 2)]);

  let mut expected = solver.state.candidates.clone();
  expected[0][1].remove(&1);
  expected[0][2].remove(&1);
  solver.apply_step(step);
  assert_eq!(solver.state.candidates.as_slice(), expected.as_slice());
  assert!(XYZWing.run(&solver).is_empty());
}

#[test]
fn xyz_wing_requires_visibility_of_the_pivot() {
  let mut solver = wing();
  solver.state.candidates[0][1].remove(&1);
  solver.state.candidates[0][2].remove(&1);
  // (1, 4) sees both wings but not the pivot.
  assert!(solver.state.candidates[1][4].contains(&1));
  assert!(XYZWing.run(&solver).is_empty());
}

#[test]
fn xyz_wing_requires_distinct_pairs_from_the_pivot() {
  let mut solver = wing();
  for pair in [[1, 2], [1, 5]] {
    solver.state.candidates[1][1] = CandidateSet::from(pair);
    assert!(XYZWing.run(&solver).is_empty());
  }
}

#[test]
fn xyz_wing_skips_a_naked_triple() {
  let mut solver = wing();
  solver.state.candidates[0][4] = CandidateSet::all_candidates(9);
  solver.state.candidates[0][2] = CandidateSet::from([1, 2]);
  assert!(XYZWing.run(&solver).is_empty());
}

#[test]
fn xyz_wing_solves_classic_puzzle_without_forcing_chains() {
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid_string("
    001400600
    002093807
    000007500
    010045020
    000900000
    008070000
    500300940
    000000060
    920000000
  ");
  let result = LogicalSolver::new(constraints)
    .without_techniques([TechniqueKind::NishioForcingChain])
    .solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert!(result.steps.iter().any(|step| step.technique_kind == TechniqueKind::XYZWing));
  assert_eq!(result.solution.unwrap(), Grid::from_string("
    791458632
    452693817
    863127594
    619845723
    275931486
    348276159
    587362941
    134789265
    926514378
  "));
}
