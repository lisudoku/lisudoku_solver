use crate::{solver::{SolveState, GridCheckResult}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, Region, SudokuConstraints}};

#[test]
fn check_solved_rejects_extra_region_value_conflict() {
  let constraints = SudokuConstraints::new(4)
    .with_extra_regions(
      [
        Region(vec![
          CellPosition::new(1, 0), CellPosition::new(1, 1),
          CellPosition::new(1, 2), CellPosition::new(2, 2),
        ]),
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
        state_type: InvalidStateType::AreaValueConflict,
        area: Area::Region(4),
        values: vec![3],
      }
    )
  );
}

#[test]
fn check_solved_accepts_valid_extra_region() {
  let constraints = SudokuConstraints::new(4)
    .with_extra_regions(
      [
        Region(vec![
          CellPosition::new(1, 0), CellPosition::new(1, 1),
          CellPosition::new(0, 1), CellPosition::new(2, 1),
        ]),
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
fn disjoint_groups_follow_explicit_extra_regions() {
  let grid = Grid::from_string("
    1234
    3421
    4312
    2143
  ");
  let constraints = SudokuConstraints::new(4)
    .with_extra_regions([Region(vec![
      CellPosition::new(0, 0), CellPosition::new(0, 1),
      CellPosition::new(1, 0), CellPosition::new(3, 2),
    ])]);
  let classic = SolveState::from_constraints_and_grid(constraints.clone(), grid.clone());
  assert_eq!(classic.check_solved(), GridCheckResult::solved());

  // The top-left cells of the first and last boxes both contain 1.
  let state = SolveState::from_constraints_and_grid(constraints.with_disjoint_groups(), grid);
  assert_eq!(
    state.check_solved(),
    GridCheckResult::unsolved(InvalidStateReason {
      state_type: InvalidStateType::AreaValueConflict,
      area: Area::Region(5),
      values: vec![1],
    })
  );
}
