use ntest::timeout;

use crate::{solver::logical::logical_solver::LogicalSolver, types::{CellPosition, FixedNumber, Grid, SolutionType, SudokuConstraints, Thermo}};

// UK Sudoku Championship 2022 booklet - 9x9 thermo https://ukpuzzles.org/file_download.php?fileid=247&md5=c200e06d8822177932d906103919ceba
#[test]
#[timeout(2000)]
fn solves_thermo_9x9_uk_2022_ib_medium_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(2, 2, 2),
        FixedNumber::new(2, 6, 4),
        FixedNumber::new(3, 4, 5),
        FixedNumber::new(5, 4, 1),
        FixedNumber::new(6, 2, 9),
        FixedNumber::new(6, 6, 5),
      ]
    )
    .with_thermos(
      [
        Thermo(vec![
          CellPosition::new(0, 6),
          CellPosition::new(0, 5),
          CellPosition::new(0, 4),
          CellPosition::new(0, 3),
          CellPosition::new(0, 2),
          CellPosition::new(0, 1),
          CellPosition::new(0, 0),
        ]),
        Thermo(vec![
          CellPosition::new(2, 0),
          CellPosition::new(3, 0),
          CellPosition::new(4, 0),
          CellPosition::new(5, 0),
          CellPosition::new(6, 0),
          CellPosition::new(7, 0),
          CellPosition::new(8, 0),
        ]),
        Thermo(vec![
          CellPosition::new(2, 5),
          CellPosition::new(2, 4),
          CellPosition::new(2, 3),
        ]),
        Thermo(vec![
          CellPosition::new(3, 2),
          CellPosition::new(4, 2),
          CellPosition::new(5, 2),
        ]),
        Thermo(vec![
          CellPosition::new(5, 6),
          CellPosition::new(4, 6),
          CellPosition::new(3, 6),
        ]),
        Thermo(vec![
          CellPosition::new(6, 3),
          CellPosition::new(6, 4),
          CellPosition::new(6, 5),
        ]),
        Thermo(vec![
          CellPosition::new(6, 8),
          CellPosition::new(5, 8),
          CellPosition::new(4, 8),
          CellPosition::new(3, 8),
          CellPosition::new(2, 8),
          CellPosition::new(1, 8),
          CellPosition::new(0, 8),
        ]),
        Thermo(vec![
          CellPosition::new(8, 2),
          CellPosition::new(8, 3),
          CellPosition::new(8, 4),
          CellPosition::new(8, 5),
          CellPosition::new(8, 6),
          CellPosition::new(8, 7),
          CellPosition::new(8, 8),
        ]),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert!(solver.state.candidates_active);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 9, 8, 6, 5, 4, 2, 1, 3, 7 ],
      vec![ 3, 5, 4, 7, 8, 1, 2, 9, 6 ],
      vec![ 1, 7, 2, 9, 6, 3, 4, 8, 5 ],
      vec![ 2, 6, 3, 8, 5, 7, 9, 1, 4 ],
      vec![ 4, 1, 7, 6, 2, 9, 8, 5, 3 ],
      vec![ 5, 9, 8, 3, 1, 4, 7, 6, 2 ],
      vec![ 6, 3, 9, 4, 7, 8, 5, 2, 1 ],
      vec![ 7, 2, 5, 1, 9, 6, 3, 4, 8 ],
      vec![ 8, 4, 1, 2, 3, 5, 6, 7, 9 ],
    ])
  );
  insta::assert_yaml_snapshot!("solves_thermo_9x9_uk_2022_ib_medium_puzzle", result.steps);
}

#[test]
fn finds_no_solution_for_thermo_9x9_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [FixedNumber::new(8, 1, 9)]
    )
    .with_thermos(
      [
        Thermo(vec![
          CellPosition::new(0, 0),
          CellPosition::new(1, 0),
          CellPosition::new(2, 0),
          CellPosition::new(3, 0),
          CellPosition::new(4, 0),
          CellPosition::new(5, 0),
          CellPosition::new(6, 0),
          CellPosition::new(7, 0),
          CellPosition::new(8, 0),
        ]),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::None);
}

// https://github.com/lisudoku/lisudoku_solver/issues/68
#[test]
#[timeout(2000)]
fn solves_thermo_9x9_hard_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_thermos(
      [
        Thermo(vec![
          CellPosition::new(0, 6), CellPosition::new(1, 5), CellPosition::new(1, 4),
          CellPosition::new(2, 3), CellPosition::new(3, 3),
        ]),
        Thermo(vec![
          CellPosition::new(1, 2), CellPosition::new(0, 2), CellPosition::new(0, 1),
          CellPosition::new(0, 0), CellPosition::new(1, 0), CellPosition::new(2, 0),
        ]),
        Thermo(vec![
          CellPosition::new(1, 2), CellPosition::new(0, 2), CellPosition::new(0, 3),
          CellPosition::new(0, 4), CellPosition::new(0, 5),
        ]),
        Thermo(vec![
          CellPosition::new(4, 3), CellPosition::new(4, 4), CellPosition::new(3, 4),
          CellPosition::new(3, 5), CellPosition::new(2, 5), CellPosition::new(2, 6),
          CellPosition::new(1, 6), CellPosition::new(1, 7),
        ]),
        Thermo(vec![
          CellPosition::new(5, 0), CellPosition::new(5, 1), CellPosition::new(4, 2),
          CellPosition::new(3, 2), CellPosition::new(2, 2), CellPosition::new(1, 1),
        ]),
        Thermo(vec![
          CellPosition::new(6, 5), CellPosition::new(5, 6),
        ]),
        Thermo(vec![
          CellPosition::new(7, 7), CellPosition::new(6, 7), CellPosition::new(5, 7),
          CellPosition::new(4, 7), CellPosition::new(3, 7),
        ]),
        Thermo(vec![
          CellPosition::new(8, 1), CellPosition::new(7, 2), CellPosition::new(7, 3),
          CellPosition::new(6, 3), CellPosition::new(6, 4), CellPosition::new(5, 4),
          CellPosition::new(5, 5), CellPosition::new(4, 5),
        ]),
        Thermo(vec![
          CellPosition::new(8, 5), CellPosition::new(8, 6), CellPosition::new(8, 7),
          CellPosition::new(8, 8), CellPosition::new(7, 8), CellPosition::new(6, 8),
          CellPosition::new(5, 8),
        ]),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 5, 4, 3, 6, 7, 9, 1, 8, 2 ],
      vec![ 6, 8, 1, 2, 4, 3, 7, 9, 5 ],
      vec![ 9, 2, 7, 8, 1, 5, 6, 3, 4 ],
      vec![ 2, 6, 5, 9, 3, 4, 8, 7, 1 ],
      vec![ 7, 9, 4, 1, 2, 8, 5, 6, 3 ],
      vec![ 1, 3, 8, 5, 6, 7, 2, 4, 9 ],
      vec![ 3, 7, 6, 4, 5, 1, 9, 2, 8 ],
      vec![ 8, 5, 2, 3, 9, 6, 4, 1, 7 ],
      vec![ 4, 1, 9, 7, 8, 2, 3, 5, 6 ],
    ])
  );
  insta::assert_yaml_snapshot!("solves_thermo_9x9_hard_puzzle", result.steps);
}
