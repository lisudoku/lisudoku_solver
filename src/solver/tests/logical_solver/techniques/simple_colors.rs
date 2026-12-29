use crate::{solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, simple_colors::SimpleColors}}}, types::{CellPosition, SudokuConstraints}};

fn empty_grid() -> LogicalSolver {
  let mut solver = LogicalSolver::new(SudokuConstraints::new(9));
  solver.state.candidates = solver.state.compute_all_cell_candidates();
  solver.state.candidates_active = true;
  solver
}

fn strong_link(s: &mut LogicalSolver, row: bool, line: usize, a: usize, b: usize) {
  for i in 0..9 {
    if i == a || i == b { continue }
    let (r, c) = if row { (line, i) } else { (i, line) };
    s.state.candidates[r][c].remove(&5);
  }
}

#[test]
fn trap_sees_both_colors_of_the_same_chain() {
  let mut solver = empty_grid();
  strong_link(&mut solver, true, 0, 0, 4);
  strong_link(&mut solver, false, 4, 0, 4);
  strong_link(&mut solver, true, 4, 4, 1);
  let steps = SimpleColors.run(&solver);
  let step = &steps[0];
  assert_eq!(step.values, vec![5]);
  assert!(step.affected_cells.contains(&CellPosition::new(1, 1)));
  assert!(!step.affected_cells.contains(&CellPosition::new(1, 2)));
  solver.apply_step(step);
  assert!(solver.state.candidates[1][1].contains(&6));
  assert!(!solver.state.candidates[1][1].contains(&5));
}

#[test]
fn wrap_eliminates_every_member_of_the_conflicting_color() {
  let mut solver = empty_grid();
  strong_link(&mut solver, true, 0, 0, 2);
  strong_link(&mut solver, false, 2, 0, 2);
  let steps = SimpleColors.run(&solver);
  assert_eq!(steps[0].affected_cells, vec![CellPosition::new(0, 0), CellPosition::new(2, 2)]);
}

#[test]
fn does_not_mix_independent_components() {
  let mut solver = empty_grid();
  strong_link(&mut solver, true, 0, 0, 4);
  strong_link(&mut solver, true, 4, 4, 1);
  assert!(SimpleColors.run(&solver).is_empty());
}
