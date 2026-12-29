use crate::{
  solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, killer_interactions::*}}, types::CandidateSet},
  types::{CellPosition, KillerCage, Region, SudokuConstraints},
};

fn example(sum: u32, cells: Vec<CellPosition>) -> LogicalSolver {
  let constraints = SudokuConstraints::new(9).with_killer_cages([KillerCage {
    sum: Some(sum), region: Region(cells),
  }]);
  let mut solver = LogicalSolver::new(constraints);
  solver.state.candidates = solver.state.compute_all_cell_candidates();
  solver.state.candidates_active = true;
  solver
}

#[test]
fn advanced_rejects_a_combination_that_empties_an_outside_cell() {
  let p = CellPosition::new;
  let mut solver = example(11, vec![p(0, 2), p(1, 2), p(2, 2)]);
  solver.state.candidates[0][2] = CandidateSet::from([2, 3]);
  solver.state.candidates[1][2] = CandidateSet::from([4, 7, 8]);
  solver.state.candidates[2][2] = CandidateSet::from([1, 5]);
  assert!(KillerAdvancedCandidateUpdate.run(&solver).is_empty());
  // R2C3 = 8 forces the other two cells to be 1 and 2 in some order.
  solver.state.candidates[2][0] = CandidateSet::from([1, 2]);
  let steps = KillerAdvancedCandidateUpdate.run(&solver);
  assert!(steps.iter().any(|step| step.affected_cells == [p(1, 2)] && step.values == [8]));
  for step in steps { solver.apply_step(&step); }
  assert!(solver.state.candidates[1][2].contains(&7));
}

#[test]
fn a_peer_must_see_every_possible_location_of_the_digit() {
  let p = CellPosition::new;
  let solver = example(3, vec![p(0, 0), p(0, 1)]);
  let steps = KillerCommonPeerElimination.run(&solver);
  assert!(steps.iter().any(|step| step.affected_cells == [p(0, 7)] && step.values == [1, 2]));
  assert!(!steps.iter().any(|step| step.affected_cells == [p(7, 0)]));
  assert!(!steps.iter().any(|step| step.affected_cells == [p(0, 0)]));
}

#[test]
fn no_elimination_from_an_optional_digit() {
  let p = CellPosition::new;
  let solver = example(5, vec![p(0, 0), p(0, 1)]);
  assert!(KillerCommonPeerElimination.run(&solver).is_empty());
}
// #121: the visible top-right cage in "A Spectrum of Possibilities".
#[test]
fn sum_21_forces_an_eight_in_row_two_and_eliminates_it_from_r2c3() {
  use crate::types::FixedNumber;
  let p = CellPosition::new;
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([
      FixedNumber::new(0, 3, 1), FixedNumber::new(0, 6, 5),
      FixedNumber::new(1, 3, 9), FixedNumber::new(1, 4, 3), FixedNumber::new(1, 5, 2),
      FixedNumber::new(2, 3, 7), FixedNumber::new(2, 4, 5), FixedNumber::new(2, 5, 4),
      FixedNumber::new(3, 4, 2),
    ])
    .with_killer_cages([
      KillerCage { sum: Some(21), region: Region(vec![p(0, 7), p(1, 6), p(1, 7)]) },
      KillerCage { sum: Some(11), region: Region(vec![p(0, 2), p(1, 2)]) },
    ]);
  let mut solver = LogicalSolver::new(constraints);
  solver.state.candidates = solver.state.compute_all_cell_candidates();
  solver.state.candidates_active = true;
  // With the pencil marks in the screenshot the only sets are 7+6+8
  // and 9+4+8. The eight must go to R2C7 or R2C8.
  solver.state.candidates[0][7] = CandidateSet::from([7, 9]);
  solver.state.candidates[0][2] = CandidateSet::from([3, 4, 7]);
  solver.state.candidates[1][2] = CandidateSet::from([4, 7, 8]);
  let steps = KillerCommonPeerElimination.run(&solver);
  let step = steps.iter().find(|s| s.affected_cells == [p(1, 2)]).unwrap();
  assert_eq!(step.values, [8]);
  solver.apply_step(step);
  assert_eq!(solver.state.candidates[1][2], CandidateSet::from([4, 7]));
}
