use crate::{
  BruteSolver, LogicalSolver,
  solver::{SolveState, logical::techniques::{TechniqueDefinition, TechniqueKind, rossini_candidate_update::RossiniCandidateUpdate}, types::{CandidateSet, Puzzle}},
  types::{Area, CellPosition, ConstraintError, Grid, RossiniArrow, RossiniDirection::*, RossiniSide::*, SolutionType, SudokuConstraints},
};

#[test]
fn rossini_arrows_read_from_all_four_edges() {
  let cases = [
    (Top, [CellPosition::new(0, 1), CellPosition::new(1, 1), CellPosition::new(2, 1)]),
    (Bottom, [CellPosition::new(8, 1), CellPosition::new(7, 1), CellPosition::new(6, 1)]),
    (Left, [CellPosition::new(1, 0), CellPosition::new(1, 1), CellPosition::new(1, 2)]),
    (Right, [CellPosition::new(1, 8), CellPosition::new(1, 7), CellPosition::new(1, 6)]),
  ];
  for (side, cells) in cases {
    for (direction, values) in [(Inward, [2, 5, 8]), (Outward, [8, 5, 2])] {
      let mut grid = Grid(vec![vec![0; 9]; 9]);
      for (cell, value) in cells.into_iter().zip(values) {
        grid[cell.row][cell.col] = value;
      }
      let input = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid);
      let arrow = RossiniArrow { side, index: 1, direction };
      assert!(SolveState::new(input.clone().with_rossini_arrows([arrow])).check_partially_solved().solved, "{arrow:?}");
      let wrong = RossiniArrow { direction: if direction == Inward { Outward } else { Inward }, ..arrow };
      assert!(!SolveState::new(input.with_rossini_arrows([wrong])).check_partially_solved().solved, "{wrong:?}");
    }
  }
}

#[test]
fn rossini_unmarked_triples_must_turn() {
  for (values, expected) in [([2, 5, 8], false), ([8, 5, 2], false), ([2, 8, 5], true), ([8, 2, 5], true)] {
    let mut grid = Grid(vec![vec![0; 9]; 9]);
    grid[4][..3].copy_from_slice(&values);
    let input = SudokuConstraints::new(9).with_fixed_numbers_grid(&grid);
    assert!(SolveState::new(input.clone()).check_partially_solved().solved);
    assert_eq!(SolveState::new(input.with_rossini_arrows([])).check_partially_solved().solved, expected, "{values:?}");
  }
}

#[test]
fn rossini_serde_preserves_absent_empty_and_marked_edges() {
  for json in [
    serde_json::json!({"gridSize": 9}),
    serde_json::json!({"gridSize": 9, "rossiniArrows": []}),
    serde_json::json!({"gridSize": 9, "rossiniArrows": [
      {"side": "Top", "index": 0, "direction": "Inward"},
      {"side": "Right", "index": 8, "direction": "Outward"}
    ]}),
  ] {
    let input: SudokuConstraints = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(input).unwrap(), json);
  }
}

#[test]
fn rossini_rejects_out_of_bounds_and_duplicate_edges() {
  let arrow = RossiniArrow { side: Top, index: 0, direction: Inward };
  for arrows in [
    vec![RossiniArrow { index: 9, ..arrow }],
    vec![arrow, RossiniArrow { direction: Outward, ..arrow }],
  ] {
    let input = SudokuConstraints::new(9).with_rossini_arrows(arrows);
    assert!(matches!(Puzzle::try_from(input), Err(ConstraintError::InvalidValue { field: "rossini_arrows", .. })));
  }
}

#[test]
fn rossini_reports_unsupported_candidates_as_edge_steps() {
  let input = SudokuConstraints::new(9).with_rossini_arrows([
    RossiniArrow { side: Left, index: 4, direction: Inward },
  ]);
  let mut solver = LogicalSolver::new(input);
  solver.state.candidates_active = true;
  for row in 0..9 {
    for col in 0..9 {
      solver.state.candidates[row][col] = CandidateSet::all_candidates(9);
    }
  }
  solver.state.candidates[4][0] = CandidateSet::from([1, 2]);
  solver.state.candidates[4][1] = CandidateSet::from([3, 4]);
  solver.state.candidates[4][2] = CandidateSet::from([2, 3, 4]);

  let steps = RossiniCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 2);
  for (step, (col, removed)) in steps.iter().zip([(1, vec![4]), (2, vec![2, 3])]) {
    assert_eq!(step.technique_kind, TechniqueKind::RossiniCandidateUpdate);
    assert_eq!(step.values, removed);
    assert_eq!(step.affected_cells, [CellPosition::new(4, col)]);
    assert_eq!(step.areas.len(), 1);
    assert!(matches!(step.areas[0], Area::Rossini(_)));
    assert_eq!(solver.state.puzzle.area_cells(&step.areas[0]), [
      CellPosition::new(4, 0), CellPosition::new(4, 1), CellPosition::new(4, 2),
    ]);
  }
}

#[test]
fn rossini_solves_a_puzzle_with_two_classic_solutions() {
  let input = SudokuConstraints::new(4).with_fixed_numbers_grid_string("0204040221434321");
  assert_eq!(BruteSolver::new(input.clone()).solve().solution_count, 2);

  let input = input.with_rossini_arrows([
    RossiniArrow { side: Left, index: 0, direction: Inward },
    RossiniArrow { side: Right, index: 0, direction: Outward },
    RossiniArrow { side: Left, index: 3, direction: Outward },
    RossiniArrow { side: Right, index: 3, direction: Inward },
  ]);
  let expected = Grid(vec![vec![1, 2, 3, 4], vec![3, 4, 1, 2], vec![2, 1, 4, 3], vec![4, 3, 2, 1]]);
  let logical = LogicalSolver::new(input.clone()).solve();
  assert_eq!(logical.solution_type, SolutionType::Full);
  assert_eq!(logical.solution, Some(expected.clone()));
  for mut solver in [BruteSolver::new(input.clone()), BruteSolver::new(input).with_logic()] {
    let result = solver.solve();
    assert_eq!(result.solution_count, 1);
    assert_eq!(result.solution, Some(expected.clone()));
  }
}

#[test]
fn rossini_rejects_a_complete_classic_grid_with_unmarked_monotonic_edges() {
  let input = SudokuConstraints::new(4)
    .with_fixed_numbers_grid_string("1234341221434321")
    .with_rossini_arrows([]);
  for mut solver in [BruteSolver::new(input.clone()), BruteSolver::new(input).with_logic()] {
    assert_eq!(solver.solve().solution_count, 0);
  }
}
