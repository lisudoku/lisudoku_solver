use crate::{
  solver::{SolveState, brute::BruteSolver, logical::{LogicalSolver, techniques::TechniqueKind}, types::Puzzle},
  types::{CellPosition, Grid, SudokuConstraints, XvClue, XvKind},
};

fn p(row: usize, col: usize) -> CellPosition { CellPosition::new(row, col) }

fn candidates(c: SudokuConstraints) -> LogicalSolver {
  let mut solver = LogicalSolver::new(c).with_techniques([
    TechniqueKind::CandidateInitialization, TechniqueKind::PairCandidateUpdate,
  ]);
  solver.solve();
  solver
}

#[test]
fn whispers_filter_both_directions_and_handle_a_shared_turn() {
  let c = SudokuConstraints::new(9).with_german_whispers([vec![p(0, 1), p(1, 2), p(2, 3)]]);
  let solver = candidates(c.clone());
  assert!(!solver.state.candidates[0][1].contains(&5));
  assert!(!solver.state.candidates[1][2].contains(&5));
  assert!(solver.state.candidates[1][0].contains(&5));
  let mut grid = Grid::new(9);
  grid[1][2] = 4;
  let solver = candidates(c.with_fixed_numbers(grid.to_fixed_numbers()));
  assert_eq!(solver.state.candidates[0][1].into_iter().collect::<Vec<_>>(), vec![9]);
  assert_eq!(solver.state.candidates[2][3].into_iter().collect::<Vec<_>>(), vec![9]);
}

#[test]
fn whispers_allow_a_repeated_non_adjacent_digit_and_scale_to_six() {
  let c = SudokuConstraints::new(6).with_german_whispers([vec![p(1, 1), p(2, 2), p(3, 3)]]);
  let mut grid = Grid::new(6);
  grid[1][1] = 1;
  grid[2][2] = 4;
  grid[3][3] = 1;
  assert!(SolveState::from_constraints_and_grid(c.clone(), grid.clone()).check_partially_solved().solved);
  grid[2][2] = 3;
  assert!(!SolveState::from_constraints_and_grid(c, grid).check_partially_solved().solved);
}

#[test]
fn xv_respects_reversed_marks_and_only_enforces_unmarked_edges_when_requested() {
  let c = SudokuConstraints::new(9).with_xv([
    XvClue { kind: XvKind::X, cell_1: p(0, 1), cell_2: p(0, 0) },
    XvClue { kind: XvKind::V, cell_1: p(1, 0), cell_2: p(0, 0) },
  ]);
  let solver = candidates(c.clone());
  assert_eq!(solver.state.candidates[0][0].into_iter().collect::<Vec<_>>(), vec![1, 2, 3, 4]);
  let mut grid = Grid::new(9);
  grid[0][0] = 1;
  grid[0][1] = 9;
  grid[1][0] = 4;
  assert!(SolveState::from_constraints_and_grid(c.clone().with_xv_negative(), grid.clone()).check_partially_solved().solved);
  grid[1][1] = 6;
  assert!(SolveState::from_constraints_and_grid(c.clone(), grid.clone()).check_partially_solved().solved);
  assert!(!SolveState::from_constraints_and_grid(c.with_xv_negative(), grid).check_partially_solved().solved);
}

#[test]
fn checks_filled_grids_and_serde_input_in_both_search_modes() {
  let c: SudokuConstraints = serde_json::from_str(r#"{"gridSize":4,"xv":[{"kind":"V","cell1":{"row":0,"col":0},"cell2":{"row":0,"col":1}}]}"#).unwrap();
  let invalid = c.with_fixed_numbers_grid_string("1234341221434321");
  assert_eq!(BruteSolver::new(invalid.clone()).solve().solution_count, 0);
  assert_eq!(BruteSolver::new(invalid).with_logic().solve().solution_count, 0);
  let valid = SudokuConstraints::new(4).with_german_whispers([vec![p(0, 0), p(1, 0)]])
    .with_fixed_numbers_grid_string("0234341221434321");
  assert_eq!(BruteSolver::new(valid.clone()).solve().solution_count, 1);
  assert_eq!(BruteSolver::new(valid).with_logic().solve().solution_count, 1);
}

#[test]
fn rejects_invalid_coordinates_and_non_edges() {
  assert!(Puzzle::try_from(SudokuConstraints::new(9).with_xv([
    XvClue { kind: XvKind::V, cell_1: p(0, 0), cell_2: p(1, 1) }
  ])).is_err());
  assert!(Puzzle::try_from(SudokuConstraints::new(9).with_german_whispers([vec![p(0, 0), p(9, 0)]])).is_err());
}
// Issue #59, collection 45. Every unmarked orthogonal edge excludes 5 and 10.
#[test]
fn solves_xv_with_negative_condition() {
  let edges = [
    (1, 11, XvKind::V), (34, 44, XvKind::V), (36, 46, XvKind::V),
    (21, 31, XvKind::X), (22, 32, XvKind::X), (23, 33, XvKind::X),
    (25, 35, XvKind::X), (26, 36, XvKind::X), (27, 37, XvKind::X),
    (22, 23, XvKind::X), (25, 26, XvKind::X), (32, 33, XvKind::X),
    (35, 36, XvKind::X), (44, 45, XvKind::X),
  ];
  let c = SudokuConstraints::new(9).with_fixed_numbers_grid_string("
    000000000
    010203040
    000000000
    000000000
    000000000
    080070090
    300000004
    000000000
    000000000
  ").with_xv(edges.map(|(a, b, kind)| XvClue {
    kind, cell_1: p(a / 10, a % 10), cell_2: p(b / 10, b % 10),
  })).with_xv_negative();
  let result = LogicalSolver::new(c.clone()).solve();
  assert_eq!(result.solution_type, crate::types::SolutionType::Full);
  assert!(SolveState::from_constraints_and_grid(c, result.solution.unwrap()).check_solved().solved);
}
// WPF Sudoku Grand Prix 2025, Round 1 instruction booklet, example 13 (#84).
#[test]
fn solves_german_whispers_gp_example() {
  let c = SudokuConstraints::new(9).with_fixed_numbers_grid_string("
    070009000
    300010002
    000800070
    001000300
    090006000
    400020001
    000700080
    007000400
    080004000
  ").with_german_whispers([(0, 3), (0, 7), (3, 8), (7, 8)].map(|(start, end)| {
    (start..=end).map(|row| p(row, end + start - row)).collect()
  }));
  let expected = Grid::from_string("
    872459136
    349617852
    516832974
    621578349
    793146528
    458923761
    234791685
    967285413
    185364297
  ");
  let result = LogicalSolver::new(c.clone()).solve();
  assert_eq!(result.solution.unwrap(), expected);
  assert_eq!(BruteSolver::new(c).with_logic().solve().solution_count, 1);
}
