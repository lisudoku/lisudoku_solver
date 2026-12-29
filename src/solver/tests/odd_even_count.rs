use crate::solver::{SolveState, brute::BruteSolver, logical::LogicalSolver};
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, odd_even_count_candidate_update::OddEvenCountCandidateUpdate};
use crate::solver::types::{CandidateSet, Puzzle};
use crate::types::{Area, CellPosition, FixedNumber, Grid, SolutionType, SudokuConstraints};

fn cells(positions: &[(usize, usize)]) -> Vec<CellPosition> {
  positions.iter().map(|&(row, col)| CellPosition::new(row, col)).collect()
}

fn assert_unique_solution(constraints: SudokuConstraints, expected: Grid) {
  let result = LogicalSolver::new(constraints.clone()).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(result.solution.unwrap(), expected);

  for mut solver in [BruteSolver::new(constraints.clone()), BruteSolver::new(constraints).with_logic()] {
    let result = solver.solve();
    assert_eq!(result.solution_count, 1);
    assert_eq!(result.solution.unwrap(), expected);
  }
}

// Both examples from https://github.com/lisudoku/lisudoku_solver/issues/94
#[test]
fn solves_6x6_with_corner_and_edge_clues() {
  let constraints = SudokuConstraints::new(6)
    .with_fixed_numbers_grid_string("
      000000
      000010
      000005
      600000
      040000
      000000
    ")
    .with_odd_even_count_cells(cells(&[
      (0, 0), (0, 3), (0, 5), (2, 1), (3, 5), (4, 4), (5, 3),
    ]));
  let expected = Grid::from_string("
    156342
    423516
    234165
    615423
    542631
    361254
  ");
  assert_unique_solution(constraints, expected);
}

#[test]
fn solves_9x9_with_overlapping_clues() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      000000000
      000000000
      012345670
      020000080
      070000090
      000090000
      000000000
      000000000
      000000000
    ")
    .with_odd_even_count_cells(cells(&[
      (0, 0), (0, 4), (0, 8), (1, 2), (1, 6), (3, 5), (4, 0),
      (4, 3), (4, 8), (5, 2), (6, 5), (8, 0), (8, 4),
    ]));
  let expected = Grid::from_string("
    396827541
    754619238
    812345679
    629473185
    173586492
    485291763
    538762914
    947158326
    261934857
  ");
  assert_unique_solution(constraints, expected);
}

#[test]
fn rejects_incorrect_count_on_an_already_filled_grid() {
  let constraints = SudokuConstraints::new(4)
    .with_fixed_numbers_grid_string("1234341221434321")
    .with_odd_even_count_cells(cells(&[(0, 1)]));
  let check = SolveState::new(constraints.clone()).check_solved();
  assert_eq!(check.invalid_state_reason.unwrap().area, Area::Cell(0, 1));
  assert_eq!(BruteSolver::new(constraints.clone()).solve().solution_count, 0);
  assert_eq!(BruteSolver::new(constraints).with_logic().solve().solution_count, 0);
}

#[test]
fn counts_only_in_bounds_neighbours() {
  let state = SolveState::new(SudokuConstraints::new(9)
    .with_odd_even_count_cells(cells(&[(0, 0), (0, 4), (4, 4)])));
  for (row, col, max) in [(0, 0, 3), (0, 4, 5), (4, 4, 8)] {
    assert_eq!(state.compute_cell_candidates(&CellPosition::new(row, col)), CandidateSet::all_candidates(max));
  }
}

#[test]
fn uses_single_parity_candidates_to_restrict_the_diagonal_neighbour() {
  let constraints = SudokuConstraints::new(6)
    .with_odd_even_count_cells(cells(&[(0, 0)]))
    .with_fixed_numbers([FixedNumber::new(0, 0, 2)])
    .with_even_cells(cells(&[(1, 0), (0, 1)]));
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_steps(&CandidateInitialization.run(&solver));
  let steps = OddEvenCountCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 1);
  assert_eq!(steps[0].technique_kind, TechniqueKind::OddEvenCountCandidateUpdate);
  assert_eq!(steps[0].affected_cells, cells(&[(1, 1)]));
  assert_eq!(steps[0].values, vec![4, 6]);
  solver.apply_steps(&steps);
  assert_eq!(solver.state.candidates[1][1], CandidateSet::from([1, 3, 5]));
}

#[test]
fn infers_an_unfilled_center_and_its_last_neighbour() {
  let constraints = SudokuConstraints::new(9)
    .with_odd_even_count_cells(cells(&[(0, 0)]))
    .with_odd_cells(cells(&[(0, 1), (1, 0)]));
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_steps(&CandidateInitialization.run(&solver));
  solver.apply_steps(&OddEvenCountCandidateUpdate.run(&solver));
  assert_eq!(solver.state.candidates[0][0], CandidateSet::from([3]));
  assert_eq!(solver.state.candidates[1][1], CandidateSet::from([1, 3, 5, 7, 9]));
}

#[test]
fn checks_partial_counts_and_respects_existing_odd_cells() {
  let constraints = SudokuConstraints::new(6)
    .with_odd_even_count_cells(cells(&[(0, 0)]))
    .with_fixed_numbers([FixedNumber::new(0, 0, 2)])
    .with_odd_cells(cells(&[(1, 0), (0, 1)]));
  assert!(!SolveState::new(constraints).check_partially_solved().solved);
}

#[test]
fn accepts_optional_json_clues_and_validates_positions() {
  let json = serde_json::json!({"gridSize": 4, "oddEvenCountCells": [{"row": 1, "col": 2}]});
  let constraints: SudokuConstraints = serde_json::from_value(json.clone()).unwrap();
  assert_eq!(constraints.odd_even_count_cells, Some(cells(&[(1, 2)])));
  assert_eq!(serde_json::to_value(constraints).unwrap(), json);
  assert_eq!(serde_json::to_value(SudokuConstraints::new(4)).unwrap(), serde_json::json!({"gridSize": 4}));
  assert!(Puzzle::try_from(SudokuConstraints::new(4).with_odd_even_count_cells(cells(&[(4, 0)]))).is_err());
}
