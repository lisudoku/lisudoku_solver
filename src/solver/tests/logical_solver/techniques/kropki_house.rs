use crate::{
  solver::{brute::BruteSolver, logical::{LogicalSolver, techniques::{
    TechniqueDefinition, TechniqueKind, kropki_house::KropkiHouse,
    candidate_initialization::CandidateInitialization,
  }}},
  types::{CellPosition, Grid, KropkiDot, SolutionType, SudokuConstraints},
};

// https://github.com/lisudoku/lisudoku_solver/issues/108
// Coordinates are one-based row and column. The two comments change the last clues.
fn cell(rc: usize) -> CellPosition { CellPosition::new(rc / 10 - 1, rc % 10 - 1) }

fn puzzle(extra: Vec<KropkiDot>) -> SudokuConstraints {
  let doubles = [(21, 31), (32, 42), (16, 26), (46, 56)];
  let consecutive = [(14, 15), (43, 44), (53, 54), (41, 42), (62, 63), (13, 14)];
  SudokuConstraints::new(6).with_kropki_dots(
    doubles.into_iter().map(|(a, b)| KropkiDot::double(cell(a), cell(b)))
      .chain(consecutive.into_iter().map(|(a, b)| KropkiDot::consecutive(cell(a), cell(b))))
      .chain(extra)
  )
}

const SOLUTION: &str = "123456 456123 234561 561234 345612 612345";

#[test]
fn solves_both_unique_kropki_grids() {
  let original = puzzle(vec![
    KropkiDot::consecutive(cell(44), cell(45)),
    KropkiDot::consecutive(cell(45), cell(46)),
  ]);
  let variant = puzzle(vec![KropkiDot::double(cell(13), cell(23))]);
  for constraints in [original, variant] {
    let result = LogicalSolver::new(constraints.clone()).solve();
    assert_eq!(result.solution_type, SolutionType::Full);
    assert_eq!(result.solution.unwrap(), Grid::from_string(SOLUTION));
    assert!(result.steps.iter().any(|s| s.technique_kind == TechniqueKind::KropkiHouse));
    let search = BruteSolver::new(constraints.clone()).solve();
    assert_eq!(search.solution_count, 1);
    assert_eq!(search.solution.unwrap(), Grid::from_string(SOLUTION));
    let brute = BruteSolver::new(constraints).with_logic().solve();
    assert_eq!(brute.solution_count, 1);
    assert_eq!(brute.solution.unwrap(), Grid::from_string(SOLUTION));
  }
}

#[test]
fn keeps_both_solutions_of_the_odd_cell_variant() {
  let constraints = puzzle(vec![]).with_odd_cells([cell(22), cell(55), cell(34)]);
  let mut solver = LogicalSolver::new(constraints.clone());
  assert_eq!(solver.solve().solution_type, SolutionType::Partial);
  for expected in [SOLUTION, "216543 354126 621354 543261 165432 432615"] {
    let grid = Grid::from_string(expected);
    for row in 0..6 {
      for col in 0..6 {
        let value = solver.state.value_at(&CellPosition::new(row, col));
        let digit = grid.0[row][col];
        if value == 0 {
          assert!(solver.state.candidates[row][col].contains(&digit));
        } else {
          assert_eq!(value, digit);
        }
      }
    }
  }
  let search = BruteSolver::new(constraints.clone()).with_solution_limit(3).solve();
  assert_eq!(search.solution_count, 2);
  let brute = BruteSolver::new(constraints).with_solution_limit(3).with_logic().solve();
  assert_eq!(brute.solution_count, 2);
}

#[test]
fn skips_large_grids_and_grids_without_dots() {
  for constraints in [
    SudokuConstraints::new(9).with_kropki_dots([KropkiDot::double(cell(11), cell(12))]),
    SudokuConstraints::new(6),
  ] {
    let mut solver = LogicalSolver::new(constraints);
    solver.apply_step(&CandidateInitialization.run(&solver)[0]);
    assert!(KropkiHouse.run(&solver).is_empty());
  }
}
