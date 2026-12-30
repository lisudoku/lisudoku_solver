use crate::{solver::{SolveState, GridCheckResult}, types::{Area, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints}};

#[test]
fn check_solved_accepts_valid_non_consecutive_grid() {
  let constraints = SudokuConstraints::new(6).with_non_consecutive();
  let grid = Grid::from_string("
    135246
    462513
    246351
    513624
    351462
    624135
  ");
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(solved, GridCheckResult::solved());
}

#[test]
fn check_solved_rejects_consecutive_peer() {
  let constraints = SudokuConstraints::new(6).with_non_consecutive();
  let grid = Grid::from_string("
    462513
    135246
    246351
    513624
    351462
    624135
  ");
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::CellInvalidValue,
        area: Area::Cell(1, 0),
        values: vec![1],
      }
    )
  );
}

#[test]
fn check_partially_solved_rejects_cell_missing_candidate() {
  let constraints = SudokuConstraints::new(4).with_non_consecutive();
  let grid = Grid::from_string("
    2030
    0000
    0000
    0000
  ");
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_partially_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::CellNoCandidates,
        area: Area::Cell(0, 1),
        values: vec![],
      }
    )
  );
}
