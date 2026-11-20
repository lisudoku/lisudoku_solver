use crate::{solver::{SolveState, GridCheckResult}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, KillerCage, Region, SudokuConstraints}};

#[test]
fn check_solved_rejects_cage_below_required_sum() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(10),
          region: Region(vec![
            CellPosition::new(0, 0),
            CellPosition::new(1, 0),
            CellPosition::new(2, 0),
          ]),
        },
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
        area: Area::KillerCage(0),
        values: vec![],
      }
    )
  );
}

#[test]
fn check_solved_rejects_cage_above_required_sum() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(9),
          region: Region(vec![
            CellPosition::new(0, 0),
            CellPosition::new(1, 0),
            CellPosition::new(1, 1),
            CellPosition::new(1, 2),
          ]),
        },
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
        area: Area::KillerCage(0),
        values: vec![],
      }
    )
  );
}

#[test]
fn check_solved_rejects_cage_with_duplicate_digits() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(9),
          region: Region(vec![
            CellPosition::new(0, 0),
            CellPosition::new(1, 0),
            CellPosition::new(1, 1),
            CellPosition::new(2, 1),
          ]),
        },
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
        area: Area::KillerCage(0),
        values: vec![2],
      }
    )
  );
}

#[test]
fn check_solved_accepts_cage_with_exact_sum_and_no_duplicates() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(10),
          region: Region(vec![
            CellPosition::new(1, 1),
            CellPosition::new(1, 2),
            CellPosition::new(2, 1),
            CellPosition::new(2, 2),
          ]),
        },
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
fn check_partially_solved_accepts_partial_cage_below_sum() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(10),
          region: Region(vec![
            CellPosition::new(1, 1),
            CellPosition::new(1, 2),
            CellPosition::new(2, 1),
            CellPosition::new(2, 2),
          ]),
        },
      ]
    );
  let grid = Grid(vec![
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 2, 0, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_partially_solved();
  assert_eq!(solved, GridCheckResult::solved());
}

#[test]
fn check_partially_solved_accepts_partial_cage_reaching_sum() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(7),
          region: Region(vec![
            CellPosition::new(1, 1),
            CellPosition::new(1, 2),
            CellPosition::new(2, 1),
            CellPosition::new(2, 2),
          ]),
        },
      ]
    );
  let grid = Grid(vec![
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 2, 0, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_partially_solved();
  assert_eq!(solved, GridCheckResult::solved());
}

#[test]
fn check_partially_solved_rejects_partial_cage_exceeding_sum() {
  let constraints = SudokuConstraints::new(4)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(6),
          region: Region(vec![
            CellPosition::new(1, 1),
            CellPosition::new(1, 2),
            CellPosition::new(2, 1),
            CellPosition::new(2, 2),
          ]),
        },
      ]
    );
  let grid = Grid(vec![
    vec![ 2, 1, 4, 3 ],
    vec![ 3, 4, 1, 2 ],
    vec![ 1, 2, 0, 4 ],
    vec![ 4, 3, 2, 1 ],
  ]);
  let solve_state = SolveState::from_constraints_and_grid(constraints, grid);
  let solved = solve_state.check_partially_solved();
  assert_eq!(
    solved,
    GridCheckResult::unsolved(
      InvalidStateReason {
        state_type: InvalidStateType::AreaConstraint,
        area: Area::KillerCage(0),
        values: vec![],
      }
    )
  );
}
