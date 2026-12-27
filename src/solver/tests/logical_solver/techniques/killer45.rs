use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, killer45::Killer45}}, types::{Area, CellPosition, FixedNumber, KillerCage, Region, SolutionStep, SudokuConstraints}};
use itertools::Itertools;

#[test]
fn killer45_eliminates_from_row_remainder() {
  let constraints = SudokuConstraints::new(6)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(4),
          region: Region(vec![ CellPosition::new(0, 0), CellPosition::new(0, 1) ]),
        },
        KillerCage {
          sum: Some(15),
          region: Region(vec![ CellPosition::new(0, 2), CellPosition::new(0, 3), CellPosition::new(0, 4) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = Killer45.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::Killer45);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(0, 5) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 1, 3, 4, 5, 6 ]);
  assert_eq!(step.areas, vec![ Area::Row(0) ]);
  assert!(solver.state.candidates[0][5].contains(&1));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[0][5];
  assert_eq!(final_candidates.len(), 1);
  assert!(!final_candidates.contains(&1));
}

#[test]
fn killer45_eliminates_from_region_remainder() {
  let constraints = SudokuConstraints::new(9)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(30),
          region: Region(vec![
            CellPosition::new(3, 3), CellPosition::new(3, 4), CellPosition::new(3, 5),
            CellPosition::new(4, 3), CellPosition::new(5, 3),
          ]),
        },
        KillerCage {
          sum: Some(11),
          region: Region(vec![ CellPosition::new(4, 5), CellPosition::new(5, 5) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = Killer45.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::Killer45);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(4, 4) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 2, 4, 5, 6, 7, 8, 9 ]);
  assert_eq!(step.areas, vec![ Area::Region(4) ]);
  assert!(solver.state.candidates[4][4].contains(&2));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[4][4];
  assert_eq!(final_candidates.len(), 2);
  assert!(!final_candidates.contains(&2));
}

#[test]
fn killer45_eliminates_from_column_with_fixed_digits() {
  let constraints = SudokuConstraints::new(6)
    .with_fixed_numbers(
      [ FixedNumber::new(0, 1, 3), FixedNumber::new(5, 1, 2) ]
    )
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(12),
          region: Region(vec![ CellPosition::new(1, 1), CellPosition::new(2, 1), CellPosition::new(3, 1) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = Killer45.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::Killer45);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(4, 1) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 1, 5, 6 ]);
  assert_eq!(step.areas, vec![ Area::Column(1) ]);
  assert!(solver.state.candidates[4][1].contains(&1));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[4][1];
  assert_eq!(final_candidates.len(), 1);
  assert!(!final_candidates.contains(&1));
}

#[test]
fn killer45_eliminates_from_column_with_partial_cages() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 4, 6), FixedNumber::new(0, 5, 5),
        FixedNumber::new(1, 2, 6), FixedNumber::new(2, 2, 5), FixedNumber::new(3, 4, 2),
        FixedNumber::new(4, 4, 1),
        FixedNumber::new(4, 2, 2),
        FixedNumber::new(6, 2, 1), FixedNumber::new(7, 2, 3), FixedNumber::new(6, 3, 7),
      ]
    )
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(21),
          region: Region(vec![
            CellPosition::new(1, 2), CellPosition::new(2, 2), CellPosition::new(2, 3),
            CellPosition::new(3, 3), CellPosition::new(3, 4), CellPosition::new(4, 4),
          ]),
        },
        KillerCage {
          sum: Some(13),
          region: Region(vec![
            CellPosition::new(4, 2), CellPosition::new(4, 3), CellPosition::new(5, 3),
          ]),
        },
        KillerCage {
          sum: Some(12),
          region: Region(vec![ CellPosition::new(0, 3), CellPosition::new(0, 4), CellPosition::new(0, 5) ]),
        },
        KillerCage {
          sum: Some(28),
          region: Region(vec![
            CellPosition::new(6, 3), CellPosition::new(6, 2), CellPosition::new(7, 2),
            CellPosition::new(7, 3), CellPosition::new(8, 3),
          ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = Killer45.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::Killer45);
  assert_eq!(step.areas, vec![ Area::Column(3) ]);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(1, 3) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 1, 3, 4, 8, 9 ]);
  assert!(solver.state.candidates[1][3].contains(&1));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[1][3];
  assert_eq!(final_candidates.len(), 1);
  assert!(!final_candidates.contains(&1));
}

fn cage(sum: u32, cells: &[(usize, usize)]) -> KillerCage {
  KillerCage {
    sum: Some(sum),
    region: Region(cells.iter().map(|&(row, col)| CellPosition::new(row, col)).collect()),
  }
}

fn killer45_steps(constraints: SudokuConstraints) -> Vec<SolutionStep> {
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&CandidateInitialization.run(&solver)[0]);
  Killer45.run(&solver)
}

#[test]
fn killer45_combines_three_adjacent_rows() {
  let steps = killer45_steps(SudokuConstraints::new(6).with_killer_cages([
    cage(15, &[(0, 0), (1, 0), (1, 1), (2, 0), (2, 1)]),
    cage(16, &[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3)]),
    cage(17, &[(0, 4), (0, 5), (1, 4), (1, 5), (2, 5)]),
  ]));

  // The three remaining cells share a row and sum to 63 - 48 = 15.
  assert_eq!(steps.len(), 3);
  for (col, step) in (2..=4).zip(steps) {
    assert_eq!(step.areas, vec![Area::Row(0), Area::Row(1), Area::Row(2)]);
    assert_eq!(step.affected_cells, vec![CellPosition::new(2, col)]);
    assert_eq!(step.values, vec![1, 2, 3]);
  }
}

#[test]
fn killer45_combines_adjacent_columns() {
  let steps = killer45_steps(SudokuConstraints::new(6).with_killer_cages([
    cage(8, &[(0, 2), (0, 3), (1, 3)]),
    cage(9, &[(2, 2), (2, 3)]),
    cage(8, &[(3, 2), (3, 3), (4, 2)]),
    cage(5, &[(5, 2), (5, 3)]),
  ]));

  // The two remaining cells can both be 6 because they are not peers.
  assert_eq!(steps.len(), 2);
  assert_eq!(steps[0].affected_cells, vec![CellPosition::new(1, 2)]);
  assert_eq!(steps[1].affected_cells, vec![CellPosition::new(4, 3)]);
  for step in steps {
    assert_eq!(step.areas, vec![Area::Column(2), Area::Column(3)]);
    assert_eq!(step.values, vec![1, 2, 3, 4, 5]);
  }
}

#[test]
fn killer45_combines_vertically_adjacent_boxes() {
  let constraints = SudokuConstraints::new(6)
    .with_killer_cages([
      cage(21, &[(0, 1), (0, 2), (1, 1), (1, 2), (2, 2), (1, 3)]),
      cage(20, &[(1, 0), (2, 0), (2, 1), (3, 0), (3, 1)]),
      // These cells were already counted in the first two cages.
      cage(8, &[(1, 1), (2, 1)]),
    ]);

  // The first cage cannot be subtracted until its cell outside the boxes is fixed.
  assert!(killer45_steps(constraints.clone()).is_empty());
  let steps = killer45_steps(constraints.with_fixed_numbers([FixedNumber::new(1, 3, 1)]));

  assert_eq!(steps.len(), 2);
  assert_eq!(steps[0].affected_cells, vec![CellPosition::new(0, 0)]);
  assert_eq!(steps[1].affected_cells, vec![CellPosition::new(3, 2)]);
  for step in steps {
    assert_eq!(step.areas, vec![Area::Region(0), Area::Region(2)]);
    assert_eq!(step.values, vec![2, 3, 4, 5, 6]);
  }
}

#[test]
fn killer45_allows_two_nines_only_in_non_peer_cells() {
  let steps = killer45_steps(SudokuConstraints::new(9).with_killer_cages([
    cage(20, &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5)]),
    cage(30, &[(1, 0), (1, 1), (1, 2), (2, 0), (2, 1)]),
    cage(21, &[(1, 3), (1, 4), (2, 3), (2, 4), (2, 5)]),
  ]));

  // The remainder is 19. Only r2c6 cannot be 1, as r1c1 and r3c3 share a box.
  assert_eq!(steps.len(), 1);
  assert_eq!(steps[0].areas, vec![Area::Region(0), Area::Region(1)]);
  assert_eq!(steps[0].affected_cells, vec![CellPosition::new(1, 5)]);
  assert_eq!(steps[0].values, vec![1]);
}
