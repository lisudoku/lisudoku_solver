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
#[test]
fn independent_negatives_apply_only_to_unmarked_orthogonal_neighbours() {
  for (a, b, consecutive, double) in [(2, 3, true, false), (2, 4, false, true), (1, 2, true, true), (2, 5, false, false)] {
    for forbid_consecutive in [false, true] {
      for forbid_double in [false, true] {
        let mut grid = Grid::new(6);
        grid[0][0] = a;
        grid[1][0] = b;
        let constraints = SudokuConstraints::new(6).with_kropki_negatives(forbid_consecutive, forbid_double);
        let valid = SolveState::from_constraints_and_grid(constraints, grid).check_partially_solved().solved;
        assert_eq!(valid, !(consecutive && forbid_consecutive || double && forbid_double));
      }
    }
  }
  let mut grid = Grid::new(6);
  grid[0][0] = 1;
  grid[0][1] = 2;
  grid[1][2] = 3;
  let c = SudokuConstraints::new(6).with_nonconsecutive()
    .with_kropki_dots([KropkiDot::double(CellPosition::new(0, 0), CellPosition::new(0, 1))]);
  assert!(SolveState::from_constraints_and_grid(c, grid).check_partially_solved().solved);
}

#[test]
fn split_flags_round_trip_and_can_override_legacy_negative() {
  use crate::types::KropkiDotType;
  let old: SudokuConstraints = serde_json::from_str(r#"{"gridSize":6,"kropkiNegative":true}"#).unwrap();
  assert_eq!(old.negative_dot_type(), Some(KropkiDotType::Negative));
  let mut c = old.clone();
  c.kropki_negative_double = Some(false);
  let json = serde_json::to_value(&c).unwrap();
  assert_eq!(json["kropkiNegativeDouble"], false);
  assert_eq!(c.negative_dot_type(), Some(KropkiDotType::NegativeConsecutive));
  assert_eq!(c.clone().with_kropki_negative(), old);
  assert_eq!(c.unset_kropki_negative().negative_dot_type(), None);
}

#[test]
fn nonconsecutive_propagates_without_any_positive_dots() {
  use crate::solver::logical::LogicalSolver;
  use crate::solver::logical::techniques::TechniqueKind::*;
  use crate::types::FixedNumber;
  let c = SudokuConstraints::new(6).with_nonconsecutive().with_fixed_numbers([FixedNumber::new(0, 0, 2)]);
  let mut solver = LogicalSolver::new(c).with_techniques([CandidateInitialization, KropkiPairCandidateUpdate]);
  solver.solve();
  let candidates = &solver.state.candidates;
  for (r, c) in [(0, 1), (1, 0)] {
    assert!(!candidates[r][c].contains(&1));
    assert!(!candidates[r][c].contains(&3));
    assert!(candidates[r][c].contains(&4));
  }
  assert!(candidates[1][1].contains(&3));
}
#[test]
fn diagonal_nonconsecutive_allows_equal_digits_outside_a_shared_box() {
  let c = SudokuConstraints::new(6).with_diagonal_nonconsecutive();
  let mut grid = Grid::new(6);
  grid[1][2] = 3;
  grid[1][3] = 4;
  grid[2][3] = 3;
  assert!(SolveState::from_constraints_and_grid(c.clone(), grid.clone()).check_partially_solved().solved);
  grid[2][3] = 2;
  assert!(!SolveState::from_constraints_and_grid(c, grid).check_partially_solved().solved);
}
