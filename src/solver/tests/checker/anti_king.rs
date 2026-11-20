use crate::{solver::{SolveState, GridCheckResult}, types::{Area, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints}};

#[test]
fn check_solved_accepts_valid_anti_king_grid() {
  let constraints = SudokuConstraints::new(6).with_anti_king();
  let grid = Grid(vec![
    vec![ 4, 5, 1, 3, 2, 6 ],
    vec![ 2, 3, 6, 4, 1, 5 ],
    vec![ 1, 4, 5, 2, 6, 3 ],
    vec![ 6, 2, 3, 1, 5, 4 ],
    vec![ 5, 1, 4, 6, 3, 2 ],
    vec![ 3, 6, 2, 5, 4, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(solved, GridCheckResult::solved());
}

#[test]
fn check_solved_rejects_king_adjacent_conflict() {
  let constraints = SudokuConstraints::new(4).with_anti_king();
  let grid = Grid(vec![
    vec![ 1, 2, 4, 3 ],
    vec![ 3, 4, 2, 1 ],
    vec![ 4, 3, 1, 2 ],
    vec![ 2, 1, 3, 4 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::CellInvalidValue,
        area: Area::Cell(0, 1),
        values: vec![2],
      }
    )
  );
}

#[test]
fn check_partially_solved_rejects_cell_without_candidates() {
  let constraints = SudokuConstraints::new(4).with_anti_king();
  let grid = Grid(vec![
    vec![ 1, 2, 4, 3 ],
    vec![ 3, 0, 2, 1 ],
    vec![ 4, 0, 0, 2 ],
    vec![ 2, 1, 3, 4 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let partially_solved = solve_state.check_partially_solved();
  assert_eq!(
    partially_solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::CellNoCandidates,
        area: Area::Cell(1, 1),
        values: vec![],
      }
    )
  );
}
