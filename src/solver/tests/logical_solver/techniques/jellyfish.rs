use crate::{solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, jellyfish::Jellyfish}}}, types::{CellPosition, SudokuConstraints}};

fn empty_grid() -> LogicalSolver {
  let mut solver = LogicalSolver::new(SudokuConstraints::new(9));
  solver.state.candidates = solver.state.compute_all_cell_candidates();
  solver.state.candidates_active = true;
  solver
}

fn fish(transpose: bool) -> LogicalSolver {
  let mut solver = empty_grid();
  for (r, keep) in [(0, [1, 4]), (2, [4, 6]), (5, [6, 8]), (7, [8, 1])] {
    for c in 0..9 {
      if !keep.contains(&c) {
        let (y, x) = if transpose { (c, r) } else { (r, c) };
        solver.state.candidates[y][x].remove(&7);
      }
    }
  }
  solver
}

#[test]
fn eliminates_only_outside_the_four_base_lines_in_both_orientations() {
  for transpose in [false, true] {
    let mut solver = fish(transpose);
    let steps = Jellyfish.run(&solver);
    let step = &steps[0];
    assert_eq!(step.values, vec![7]);
    assert_eq!(step.areas.len(), 8);
    assert_eq!(step.cells.len(), 8);
    assert_eq!(step.affected_cells.len(), 20);
    for r in [1, 3, 4, 6, 8] {
      for c in [1, 4, 6, 8] {
        let (y, x) = if transpose { (c, r) } else { (r, c) };
        assert!(step.affected_cells.contains(&CellPosition::new(y, x)));
      }
    }
    solver.apply_step(step);
    assert!(Jellyfish.run(&solver).is_empty());
    assert!(step.cells.iter().all(|cell| solver.state.candidates[cell.row][cell.col].contains(&7)));
  }
}

#[test]
fn rejects_five_cover_lines_and_embedded_x_wings() {
  let mut solver = fish(false);
  solver.state.candidates[0][2].insert(7);
  assert!(Jellyfish.run(&solver).is_empty());
  let mut solver = fish(false);
  solver.state.candidates[2][6].remove(&7);
  solver.state.candidates[2][1].insert(7);
  assert!(Jellyfish.run(&solver).is_empty());
}
