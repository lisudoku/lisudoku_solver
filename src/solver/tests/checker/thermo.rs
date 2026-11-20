use crate::{solver::{SolveState, GridCheckResult}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints, Thermo}};

#[test]
fn check_solved_rejects_non_increasing_thermo() {
  let constraints = SudokuConstraints::new(4)
    .with_thermos(
      [
        Thermo(vec![
          CellPosition::new(0, 0),
          CellPosition::new(1, 0),
          CellPosition::new(2, 0),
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
        state_type: InvalidStateType::AreaConstraint,
        area: Area::Thermo(0),
        values: vec![3, 1],
      }
    )
  );
}
