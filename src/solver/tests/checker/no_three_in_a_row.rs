use crate::solver::{GridCheckResult, SolveState, types::CandidateSet};
use crate::types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints};
use serde_json::{from_value, json, to_value};

#[test]
fn no_three_in_a_row_is_opt_in() {
  let classic = SudokuConstraints::new(6);
  let enabled = classic.clone().with_no_three_in_a_row();
  let json = json!({ "gridSize": 6, "noThreeInARow": true });
  assert_eq!(to_value(&enabled).unwrap(), json);
  assert_eq!(from_value::<SudokuConstraints>(json).unwrap(), enabled);
  assert_eq!(enabled.unset_no_three_in_a_row(), classic);
  assert_eq!(to_value(&classic).unwrap(), json!({ "gridSize": 6 }));

  // A valid classic grid with 4, 2, 6 down the first column.
  let grid = Grid::from_string("123465 465123 234651 651234 346512 512346");
  for json in [json!({ "gridSize": 6 }), json!({ "gridSize": 6, "noThreeInARow": false })] {
    let state = SolveState::from_constraints_and_grid(from_value(json).unwrap(), grid.clone());
    assert_eq!(state.check_solved(), GridCheckResult::solved());
  }

  let state = SolveState::from_constraints_and_grid(classic.with_no_three_in_a_row(), grid);
  assert_eq!(state.check_solved(), GridCheckResult::unsolved(InvalidStateReason {
    state_type: InvalidStateType::AreaConstraint,
    area: Area::Adhoc(vec![CellPosition::new(1, 0), CellPosition::new(2, 0), CellPosition::new(3, 0)]),
    values: vec![],
  }));
}

#[test]
fn rejects_horizontal_and_vertical_triples_at_the_edges() {
  for vertical in [false, true] {
    for digits in [[1, 3, 5], [2, 4, 6]] {
      let cells = [6, 7, 8].map(|i|
        if vertical { CellPosition::new(i, 8) } else { CellPosition::new(8, i) }
      );
      let mut grid = Grid::new(9);
      for (cell, digit) in cells.iter().zip(digits) {
        grid[cell.row][cell.col] = digit;
      }
      let state = SolveState::from_constraints_and_grid(SudokuConstraints::new(9).with_no_three_in_a_row(), grid);
      assert_eq!(state.check_partially_solved(), GridCheckResult::unsolved(InvalidStateReason {
        state_type: InvalidStateType::AreaConstraint,
        area: Area::Adhoc(cells.to_vec()),
        values: vec![],
      }));
    }
  }
}

#[test]
fn restricts_either_end_and_the_middle_even_across_box_boundaries() {
  for vertical in [false, true] {
    for gap in 0..3 {
      let cells = [1, 2, 3].map(|i|
        if vertical { CellPosition::new(i, 0) } else { CellPosition::new(0, i) }
      );
      let mut grid = Grid::new(6);
      for (i, cell) in cells.iter().enumerate() {
        if i != gap {
          grid[cell.row][cell.col] = 2 * i as u32 + 1;
        }
      }
      let state = SolveState::from_constraints_and_grid(SudokuConstraints::new(6).with_no_three_in_a_row(), grid);
      assert_eq!(state.compute_cell_candidates(&cells[gap]), CandidateSet::from([2, 4, 6]));
      assert!(state.check_partially_solved().solved);
    }
  }
}

#[test]
fn overlapping_triples_can_force_opposite_parities() {
  let mut grid = Grid::new(6);
  grid[0] = vec![1, 3, 0, 2, 4, 0];
  let state = SolveState::from_constraints_and_grid(SudokuConstraints::new(6).with_no_three_in_a_row(), grid);
  assert!(state.compute_cell_candidates(&CellPosition::new(0, 2)).is_empty());
  assert!(!state.check_partially_solved().solved);
}

#[test]
fn ignores_diagonals_gaps_and_unfilled_cells() {
  let mut grid = Grid::new(9);
  grid[0][0] = 1;
  grid[1][1] = 3;
  grid[2][2] = 5;
  grid[0][3] = 7;
  grid[0][6] = 9;
  let state = SolveState::from_constraints_and_grid(SudokuConstraints::new(9).with_no_three_in_a_row(), grid);
  assert!(state.check_partially_solved().solved);
}
