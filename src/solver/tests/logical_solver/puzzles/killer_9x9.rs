use crate::{solver::logical::logical_solver::LogicalSolver, types::{CellPosition, Grid, KillerCage, Region, SolutionType, SudokuConstraints}};

// https://ukpuzzles.org/file_download.php?fileid=247&md5=c200e06d8822177932d906103919ceba
#[test]
fn solves_killer_9x9_ukpuzzles_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(20),
          region: Region(vec![
            CellPosition::new(0, 0), CellPosition::new(0, 1),
            CellPosition::new(1, 0), CellPosition::new(1, 1),
          ]),
        },
        KillerCage {
          sum: Some(9),
          region: Region(vec![
            CellPosition::new(0, 2), CellPosition::new(0, 3),
          ]),
        },
        KillerCage {
          sum: Some(22),
          region: Region(vec![
            CellPosition::new(1, 2), CellPosition::new(2, 2), CellPosition::new(2, 1),
          ]),
        },
        KillerCage {
          sum: Some(17),
          region: Region(vec![
            CellPosition::new(0, 4), CellPosition::new(1, 4), CellPosition::new(2, 4),
          ]),
        },
        KillerCage {
          sum: Some(9),
          region: Region(vec![
            CellPosition::new(0, 5), CellPosition::new(0, 6),
          ]),
        },
        KillerCage {
          sum: Some(18),
          region: Region(vec![
            CellPosition::new(1, 6), CellPosition::new(2, 6), CellPosition::new(2, 7),
          ]),
        },
        KillerCage {
          sum: Some(20),
          region: Region(vec![
            CellPosition::new(0, 7), CellPosition::new(0, 8),
            CellPosition::new(1, 7), CellPosition::new(1, 8),
          ]),
        },
        KillerCage {
          sum: Some(8),
          region: Region(vec![
            CellPosition::new(2, 0), CellPosition::new(3, 0),
          ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![
            CellPosition::new(1, 3), CellPosition::new(2, 3), CellPosition::new(3, 3),
            CellPosition::new(3, 2), CellPosition::new(3, 1),
          ]),
        },
        KillerCage {
          sum: Some(27),
          region: Region(vec![
            CellPosition::new(1, 5), CellPosition::new(2, 5), CellPosition::new(3, 5),
            CellPosition::new(3, 6), CellPosition::new(3, 7),
          ]),
        },
        KillerCage {
          sum: Some(11),
          region: Region(vec![
            CellPosition::new(2, 8), CellPosition::new(3, 8),
          ]),
        },
        KillerCage {
          sum: Some(12),
          region: Region(vec![
            CellPosition::new(4, 0), CellPosition::new(4, 1), CellPosition::new(4, 2),
          ]),
        },
        KillerCage {
          sum: Some(22),
          region: Region(vec![
            CellPosition::new(4, 6), CellPosition::new(4, 7), CellPosition::new(4, 8),
          ]),
        },
        KillerCage {
          sum: Some(15),
          region: Region(vec![
            CellPosition::new(3, 4), CellPosition::new(4, 3), CellPosition::new(4, 4),
            CellPosition::new(4, 5), CellPosition::new(5, 4),
          ]),
        },
        KillerCage {
          sum: Some(8),
          region: Region(vec![
            CellPosition::new(5, 0), CellPosition::new(6, 0),
          ]),
        },
        KillerCage {
          sum: Some(30),
          region: Region(vec![
            CellPosition::new(5, 1), CellPosition::new(5, 2), CellPosition::new(5, 3),
            CellPosition::new(6, 3), CellPosition::new(7, 3),
          ]),
        },
        KillerCage {
          sum: Some(17),
          region: Region(vec![
            CellPosition::new(5, 7), CellPosition::new(5, 6), CellPosition::new(5, 5),
            CellPosition::new(6, 5), CellPosition::new(7, 5),
          ]),
        },
        KillerCage {
          sum: Some(11),
          region: Region(vec![
            CellPosition::new(5, 8), CellPosition::new(6, 8),
          ]),
        },
        KillerCage {
          sum: Some(11),
          region: Region(vec![
            CellPosition::new(6, 1), CellPosition::new(6, 2), CellPosition::new(7, 2),
          ]),
        },
        KillerCage {
          sum: Some(24),
          region: Region(vec![
            CellPosition::new(7, 0), CellPosition::new(7, 1),
            CellPosition::new(8, 0), CellPosition::new(8, 1),
          ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![
            CellPosition::new(8, 2), CellPosition::new(8, 3),
          ]),
        },
        KillerCage {
          sum: Some(19),
          region: Region(vec![
            CellPosition::new(6, 4), CellPosition::new(7, 4), CellPosition::new(8, 4),
          ]),
        },
        KillerCage {
          sum: Some(10),
          region: Region(vec![
            CellPosition::new(8, 5), CellPosition::new(8, 6),
          ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![
            CellPosition::new(6, 7), CellPosition::new(6, 6), CellPosition::new(7, 6),
          ]),
        },
        KillerCage {
          sum: Some(17),
          region: Region(vec![
            CellPosition::new(7, 7), CellPosition::new(7, 8),
            CellPosition::new(8, 7), CellPosition::new(8, 8),
          ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 6, 3, 2, 7, 9, 8, 1, 5, 4 ],
      vec![ 4, 7, 8, 1, 6, 5, 3, 9, 2 ],
      vec![ 1, 9, 5, 3, 2, 4, 7, 8, 6 ],
      vec![ 7, 2, 4, 6, 3, 9, 8, 1, 5 ],
      vec![ 8, 1, 3, 4, 5, 2, 6, 7, 9 ],
      vec![ 5, 6, 9, 8, 1, 7, 2, 4, 3 ],
      vec![ 3, 4, 6, 5, 7, 1, 9, 2, 8 ],
      vec![ 9, 8, 1, 2, 4, 3, 5, 6, 7 ],
      vec![ 2, 5, 7, 9, 8, 6, 4, 3, 1 ],
    ])
  );
  insta::assert_yaml_snapshot!(result.steps);
}

// https://www.killersudokuonline.com/tips.html
#[test]
fn solves_killer_9x9_killer_sudoku_online_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(6),
          region: Region(vec![ CellPosition::new(0, 0), CellPosition::new(0, 1) ]),
        },
        KillerCage {
          sum: Some(18),
          region: Region(vec![ CellPosition::new(0, 2), CellPosition::new(0, 3), CellPosition::new(0, 4) ]),
        },
        KillerCage {
          sum: Some(14),
          region: Region(vec![ CellPosition::new(0, 5), CellPosition::new(0, 6), CellPosition::new(0, 7) ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![ CellPosition::new(0, 8), CellPosition::new(1, 8) ]),
        },
        KillerCage {
          sum: Some(17),
          region: Region(vec![ CellPosition::new(1, 0), CellPosition::new(2, 0) ]),
        },
        KillerCage {
          sum: Some(6),
          region: Region(vec![ CellPosition::new(1, 1), CellPosition::new(2, 1) ]),
        },
        KillerCage {
          sum: Some(17),
          region: Region(vec![ CellPosition::new(1, 2), CellPosition::new(2, 2), CellPosition::new(3, 2) ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![ CellPosition::new(1, 3), CellPosition::new(2, 3), CellPosition::new(3, 3) ]),
        },
        KillerCage {
          sum: Some(4),
          region: Region(vec![ CellPosition::new(1, 4), CellPosition::new(2, 4) ]),
        },
        KillerCage {
          sum: Some(12),
          region: Region(vec![ CellPosition::new(1, 5), CellPosition::new(1, 6), CellPosition::new(1, 7) ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![ CellPosition::new(2, 5), CellPosition::new(2, 6), CellPosition::new(2, 7) ]),
        },
        KillerCage {
          sum: Some(9),
          region: Region(vec![ CellPosition::new(2, 8), CellPosition::new(3, 8) ]),
        },
        KillerCage {
          sum: Some(4),
          region: Region(vec![ CellPosition::new(3, 0), CellPosition::new(3, 1) ]),
        },
        KillerCage {
          sum: Some(23),
          region: Region(vec![ CellPosition::new(3, 5), CellPosition::new(3, 6), CellPosition::new(3, 7) ]),
        },
        KillerCage {
          sum: Some(15),
          region: Region(vec![ CellPosition::new(4, 0), CellPosition::new(4, 1), CellPosition::new(4, 2) ]),
        },
        KillerCage {
          sum: Some(16),
          region: Region(vec![ CellPosition::new(4, 6), CellPosition::new(4, 7), CellPosition::new(4, 8) ]),
        },
        KillerCage {
          sum: Some(21),
          region: Region(vec![
            CellPosition::new(3, 4), CellPosition::new(4, 3), CellPosition::new(4, 4),
            CellPosition::new(4, 5), CellPosition::new(5, 4),
          ]),
        },
        KillerCage {
          sum: Some(9),
          region: Region(vec![ CellPosition::new(5, 0), CellPosition::new(6, 0) ]),
        },
        KillerCage {
          sum: Some(24),
          region: Region(vec![ CellPosition::new(5, 1), CellPosition::new(5, 2), CellPosition::new(5, 3) ]),
        },
        KillerCage {
          sum: Some(9),
          region: Region(vec![ CellPosition::new(5, 5), CellPosition::new(6, 5), CellPosition::new(7, 5) ]),
        },
        KillerCage {
          sum: Some(14),
          region: Region(vec![ CellPosition::new(5, 6), CellPosition::new(6, 6), CellPosition::new(7, 6) ]),
        },
        KillerCage {
          sum: Some(6),
          region: Region(vec![ CellPosition::new(5, 7), CellPosition::new(5, 8) ]),
        },
        KillerCage {
          sum: Some(7),
          region: Region(vec![ CellPosition::new(6, 1), CellPosition::new(6, 2), CellPosition::new(6, 3) ]),
        },
        KillerCage {
          sum: Some(17),
          region: Region(vec![ CellPosition::new(6, 4), CellPosition::new(7, 4) ]),
        },
        KillerCage {
          sum: Some(12),
          region: Region(vec![ CellPosition::new(6, 7), CellPosition::new(7, 7) ]),
        },
        KillerCage {
          sum: Some(14),
          region: Region(vec![ CellPosition::new(6, 8), CellPosition::new(7, 8) ]),
        },
        KillerCage {
          sum: Some(12),
          region: Region(vec![ CellPosition::new(7, 0), CellPosition::new(8, 0) ]),
        },
        KillerCage {
          sum: Some(11),
          region: Region(vec![ CellPosition::new(7, 1), CellPosition::new(7, 2), CellPosition::new(7, 3) ]),
        },
        KillerCage {
          sum: Some(23),
          region: Region(vec![ CellPosition::new(8, 1), CellPosition::new(8, 2), CellPosition::new(8, 3) ]),
        },
        KillerCage {
          sum: Some(13),
          region: Region(vec![ CellPosition::new(8, 4), CellPosition::new(8, 5), CellPosition::new(8, 6) ]),
        },
        KillerCage {
          sum: Some(4),
          region: Region(vec![ CellPosition::new(8, 7), CellPosition::new(8, 8) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 4, 2, 3, 9, 6, 8, 5, 1, 7 ],
      vec![ 8, 5, 6, 4, 1, 7, 3, 2, 9 ],
      vec![ 9, 1, 7, 5, 3, 2, 6, 8, 4 ],
      vec![ 1, 3, 4, 7, 2, 6, 8, 9, 5 ],
      vec![ 2, 8, 5, 1, 4, 9, 7, 6, 3 ],
      vec![ 6, 7, 9, 8, 5, 3, 1, 4, 2 ],
      vec![ 3, 4, 1, 2, 8, 5, 9, 7, 6 ],
      vec![ 7, 6, 2, 3, 9, 1, 4, 5, 8 ],
      vec![ 5, 9, 8, 6, 7, 4, 2, 3, 1 ],
    ])
  );
  insta::assert_yaml_snapshot!(result.steps);
}
// https://github.com/lisudoku/lisudoku_solver/issues/98
#[test]
fn solves_large_killer_cages() {
  // Each two-digit coordinate is a one-based row and column.
  let cages = [
    (18, vec![11, 12, 13, 14]),
    (18, vec![15, 16, 25, 35]),
    (16, vec![17, 18, 19, 27, 29]),
    (19, vec![86, 96, 97, 98, 99]),
    (16, vec![71, 72, 73, 81]),
    (15, vec![83, 84, 94, 95]),
    (15, vec![41, 42, 51]),
    (23, vec![52, 53, 62]),
    (11, vec![31, 32]),
    (7, vec![33, 34]),
    (21, vec![26, 36, 37]),
    (19, vec![48, 57, 58, 68]),
    (36, vec![39, 49, 59, 69, 79, 87, 88, 89]),
    (14, vec![76, 77]),
    (10, vec![45, 55]),
    (18, vec![46, 56, 64, 65, 66]),
  ].into_iter().map(|(sum, cells)| KillerCage {
    sum: Some(sum),
    region: Region(cells.into_iter().map(|rc: usize| {
      CellPosition::new(rc / 10 - 1, rc % 10 - 1)
    }).collect()),
  });
  let constraints = SudokuConstraints::new(9).with_killer_cages(cages);
  let result = LogicalSolver::new(constraints).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(result.solution.unwrap(), Grid::from_string("
    817295436
    645738192
    923416758
    752963841
    369841275
    184527963
    236179584
    591384627
    478652319
  "));
}
