use crate::{solver::{SolveState, GridCheckResult}, types::{Area, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints}};

#[test]
fn check_solved_rejects_row_value_conflict() {
  let constraints = SudokuConstraints::new(4);
  let grid = Grid(vec![
    vec![ 1, 2, 1, 2 ],
    vec![ 3, 4, 3, 4 ],
    vec![ 2, 1, 2, 1 ],
    vec![ 4, 3, 4, 3 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaValueConflict,
        area: Area::Row(0),
        values: vec![1],
      }
    )
  );
}

#[test]
fn check_solved_rejects_column_value_conflict() {
  let constraints = SudokuConstraints::new(4);
  let grid = Grid(vec![
    vec![ 1, 3, 2, 4 ],
    vec![ 2, 4, 1, 3 ],
    vec![ 1, 3, 2, 4 ],
    vec![ 2, 4, 1, 3 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaValueConflict,
        area: Area::Column(0),
        values: vec![1],
      }
    )
  );
}

#[test]
fn check_solved_rejects_region_value_conflict() {
  let constraints = SudokuConstraints::new(4);
  let grid = Grid(vec![
    vec![ 1, 2, 3, 4 ],
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaValueConflict,
        area: Area::Region(0),
        values: vec![2],
      }
    )
  );
}

#[test]
fn check_solved_accepts_complete_valid_grid() {
  let constraints = SudokuConstraints::new(4);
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

#[test]
fn check_partially_solved_rejects_region_where_value_has_no_cell() {
  let constraints = SudokuConstraints::new(9);
  let grid = Grid(vec![
    vec![ 0, 0, 0, 0, 0, 0, 0, 1, 2 ],
    vec![ 0, 0, 0, 0, 1, 2, 0, 0, 0 ],
    vec![ 0, 0, 0, 0, 0, 0, 0, 0, 0 ],
    vec![ 0, 0, 0, 0, 0, 0, 0, 0, 0 ],
    vec![ 0, 2, 0, 0, 0, 0, 0, 0, 0 ],
    vec![ 0, 1, 0, 0, 0, 0, 0, 0, 0 ],
    vec![ 0, 0, 0, 0, 0, 0, 0, 0, 0 ],
    vec![ 1, 0, 0, 0, 0, 0, 0, 0, 0 ],
    vec![ 2, 0, 0, 0, 0, 0, 0, 0, 0 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_partially_solved();
  // 1 and 2 both can only be put into the same cell
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaCandidates,
        area: Area::Region(0),
        values: vec![1, 2],
      }
    )
  );
}
