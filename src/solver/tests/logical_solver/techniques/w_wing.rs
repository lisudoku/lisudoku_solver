use crate::{solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, w_wing::WWing}}, types::CandidateSet}, types::{CellPosition, SudokuConstraints}};

fn empty_grid() -> LogicalSolver {
  let mut solver = LogicalSolver::new(SudokuConstraints::new(9));
  solver.state.candidates = solver.state.compute_all_cell_candidates();
  solver.state.candidates_active = true;
  solver
}

fn example() -> LogicalSolver {
  let mut solver = empty_grid();
  for r in 0..9 {
    if r != 0 && r != 8 { solver.state.candidates[r][4].remove(&3); }
  }
  for (r, c) in [(0, 0), (8, 8)] {
    solver.state.candidates[r][c] = CandidateSet::from([3, 7]);
  }
  solver
}

#[test]
fn removes_only_the_other_digit_from_common_peers() {
  let mut solver = example();
  let steps = WWing.run(&solver);
  let step = &steps[0];
  assert_eq!(step.values, vec![7]);
  assert_eq!(step.affected_cells.len(), 2);
  for (r, c) in [(0, 8), (8, 0)] {
    assert!(step.affected_cells.contains(&CellPosition::new(r, c)));
  }
  solver.apply_step(step);
  assert!(!solver.state.candidates[0][8].contains(&7));
  assert!(solver.state.candidates[0][8].contains(&3));
  assert!(solver.state.candidates[0][2].contains(&7));
  assert!(WWing.run(&solver).is_empty());
}

#[test]
fn requires_a_strong_link_and_matching_bivalue_cells() {
  let mut solver = example();
  solver.state.candidates[3][4].insert(3);
  assert!(WWing.run(&solver).is_empty());
  let mut solver = example();
  solver.state.candidates[8][8] = CandidateSet::from([3, 6]);
  assert!(WWing.run(&solver).is_empty());
  solver.state.candidates[8][8].insert(7);
  assert!(WWing.run(&solver).is_empty());
}
