use crate::{solver::{SolveState, GridCheckResult}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, KropkiDot, SudokuConstraints}};

#[test]
fn check_solved_accepts_all_kropki_dots() {
  let constraints = SudokuConstraints::new(4)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(0, 1)),
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(1, 0)),
        KropkiDot::consecutive(CellPosition::new(0, 2), CellPosition::new(0, 3)),
        KropkiDot::consecutive(CellPosition::new(1, 0), CellPosition::new(1, 1)),
        KropkiDot::consecutive(CellPosition::new(1, 2), CellPosition::new(1, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 0), CellPosition::new(2, 1)),
        KropkiDot::consecutive(CellPosition::new(2, 1), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(2, 1), CellPosition::new(2, 2)),
        KropkiDot::consecutive(CellPosition::new(2, 2), CellPosition::new(2, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 2), CellPosition::new(3, 2)),
        KropkiDot::consecutive(CellPosition::new(3, 0), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(3, 1), CellPosition::new(3, 2)),
        KropkiDot::double(CellPosition::new(1, 1), CellPosition::new(2, 1)),
        KropkiDot::double(CellPosition::new(1, 3), CellPosition::new(2, 3)),
        KropkiDot::double(CellPosition::new(3, 2), CellPosition::new(3, 3)),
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

#[test]
fn check_partially_solved_accepts_kropki_dots_with_blank_cells() {
  let constraints = SudokuConstraints::new(4)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(0, 1)),
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(1, 0)),
        KropkiDot::consecutive(CellPosition::new(0, 2), CellPosition::new(0, 3)),
        KropkiDot::consecutive(CellPosition::new(1, 0), CellPosition::new(1, 1)),
        KropkiDot::consecutive(CellPosition::new(1, 2), CellPosition::new(1, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 0), CellPosition::new(2, 1)),
        KropkiDot::consecutive(CellPosition::new(2, 1), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(2, 1), CellPosition::new(2, 2)),
        KropkiDot::consecutive(CellPosition::new(2, 2), CellPosition::new(2, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 2), CellPosition::new(3, 2)),
        KropkiDot::consecutive(CellPosition::new(3, 0), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(3, 1), CellPosition::new(3, 2)),
        KropkiDot::double(CellPosition::new(1, 1), CellPosition::new(2, 1)),
        KropkiDot::double(CellPosition::new(1, 3), CellPosition::new(2, 3)),
        KropkiDot::double(CellPosition::new(3, 2), CellPosition::new(3, 3)),
      ]
    );
  let grid = Grid(vec![
    vec![ 2, 0, 4, 0 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 0, 0, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_partially_solved();
  assert_eq!(solved, GridCheckResult::solved());
}

#[test]
fn check_solved_rejects_non_consecutive_pair_on_consecutive_dot() {
  let constraints = SudokuConstraints::new(4)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 1), CellPosition::new(0, 2)),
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
        state_type: InvalidStateType::AreaConstraint,
        area: Area::KropkiDot(0),
        values: vec![],
      }
    )
  );
}

#[test]
fn check_solved_rejects_non_double_pair_on_double_dot() {
  let constraints = SudokuConstraints::new(4)
    .with_kropki_dots(
      [
        KropkiDot::double(CellPosition::new(0, 1), CellPosition::new(0, 2)),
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
        state_type: InvalidStateType::AreaConstraint,
        area: Area::KropkiDot(0),
        values: vec![],
      }
    )
  );
}

#[test]
fn check_solved_rejects_unmarked_consecutive_pair_with_negative_kropki() {
  let constraints = SudokuConstraints::new(4)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(0, 1)),
      ]
    )
    .with_kropki_negative();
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
        state_type: InvalidStateType::AreaConstraint,
        area: Area::KropkiDot(1),
        values: vec![],
      }
    )
  );
}

#[test]
fn check_solved_accepts_all_dots_with_negative_kropki() {
  let constraints = SudokuConstraints::new(4)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(0, 1)),
        KropkiDot::consecutive(CellPosition::new(0, 0), CellPosition::new(1, 0)),
        KropkiDot::consecutive(CellPosition::new(0, 2), CellPosition::new(0, 3)),
        KropkiDot::consecutive(CellPosition::new(0, 3), CellPosition::new(1, 3)),
        KropkiDot::consecutive(CellPosition::new(1, 0), CellPosition::new(1, 1)),
        KropkiDot::consecutive(CellPosition::new(1, 2), CellPosition::new(1, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 0), CellPosition::new(2, 1)),
        KropkiDot::consecutive(CellPosition::new(2, 1), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(2, 1), CellPosition::new(2, 2)),
        KropkiDot::consecutive(CellPosition::new(2, 2), CellPosition::new(2, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 2), CellPosition::new(3, 2)),
        KropkiDot::consecutive(CellPosition::new(3, 0), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(3, 1), CellPosition::new(3, 2)),
        KropkiDot::double(CellPosition::new(1, 1), CellPosition::new(2, 1)),
        KropkiDot::double(CellPosition::new(1, 3), CellPosition::new(2, 3)),
        KropkiDot::double(CellPosition::new(3, 2), CellPosition::new(3, 3)),
      ]
    )
    .with_kropki_negative();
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
