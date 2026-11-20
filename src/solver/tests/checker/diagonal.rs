use crate::{solver::{SolveState, GridCheckResult}, types::{Area, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints}};

#[test]
fn check_solved_rejects_primary_diagonal_value_conflict() {
  let constraints = SudokuConstraints::new(4).with_primary_diagonal();
  let grid = Grid(vec![
    vec![ 2, 1, 3, 4 ],
    vec![ 4, 3, 1, 2 ],
    vec![ 1, 4, 2, 3 ],
    vec![ 3, 2, 4, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaValueConflict,
        area: Area::PrimaryDiagonal,
        values: vec![2],
      }
    )
  );
}

#[test]
fn check_solved_rejects_secondary_diagonal_value_conflict() {
  let constraints = SudokuConstraints::new(4).with_secondary_diagonal();
  let grid = Grid(vec![
    vec![ 2, 1, 3, 4 ],
    vec![ 4, 3, 1, 2 ],
    vec![ 1, 4, 2, 3 ],
    vec![ 3, 2, 4, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaValueConflict,
        area: Area::SecondaryDiagonal,
        values: vec![4],
      }
    )
  );
}

#[test]
fn check_solved_accepts_valid_grid_with_both_diagonals() {
  let constraints = SudokuConstraints::new(4).with_diagonals();
  let grid = Grid(vec![
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 2, 3, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(solved, GridCheckResult::solved());
}
