use crate::{solver::{SolveState, GridCheckResult}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints}};

#[test]
fn check_solved_rejects_even_value_in_odd_cell() {
  let constraints = SudokuConstraints::new(4)
    .with_even_cells(
      [
        CellPosition::new(0, 0), CellPosition::new(0, 2), CellPosition::new(3, 2),
      ]
    )
    .with_odd_cells(
      [
        CellPosition::new(0, 1), CellPosition::new(0, 3), CellPosition::new(3, 0),
      ]
    );
  let grid = Grid(vec![
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 2, 3, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::CellInvalidValue,
        area: Area::Cell(3, 0),
        values: vec![4],
      }
    )
  );
}

#[test]
fn check_solved_rejects_odd_value_in_even_cell() {
  let constraints = SudokuConstraints::new(4)
    .with_even_cells(
      [
        CellPosition::new(0, 0), CellPosition::new(0, 2), CellPosition::new(3, 3),
      ]
    )
    .with_odd_cells(
      [
        CellPosition::new(0, 1), CellPosition::new(0, 3), CellPosition::new(3, 1),
      ]
    );
  let grid = Grid(vec![
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 2, 3, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::CellInvalidValue,
        area: Area::Cell(3, 3),
        values: vec![1],
      }
    )
  );
}

#[test]
fn check_solved_accepts_valid_odd_even_grid() {
  let constraints = SudokuConstraints::new(4)
    .with_even_cells(
      [
        CellPosition::new(0, 0), CellPosition::new(0, 2), CellPosition::new(3, 2),
      ]
    )
    .with_odd_cells(
      [
        CellPosition::new(0, 1), CellPosition::new(0, 3), CellPosition::new(3, 1),
      ]
    );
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
