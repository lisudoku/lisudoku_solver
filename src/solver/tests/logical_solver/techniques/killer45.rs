use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, killer45::Killer45}}, types::{Area, CellPosition, FixedNumber, KillerCage, Region, SudokuConstraints}};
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
#[test]
fn killer45_handles_large_remainders_and_counts_overlapping_cells_once() {
  let p = CellPosition::new;
  let constraints = SudokuConstraints::new(6).with_killer_cages([
    KillerCage { sum: Some(3), region: Region(vec![p(0, 0), p(0, 3)]) },
    KillerCage { sum: Some(5), region: Region(vec![p(0, 3), p(0, 2)]) },
  ]);
  let mut solver = LogicalSolver::new(constraints);
  solver.apply_step(&CandidateInitialization.run(&solver)[0]);
  let steps = Killer45.run(&solver);
  assert_eq!(steps.len(), 4);
  for step in steps {
    assert_eq!(step.areas, [Area::Row(0)]);
    assert_eq!(step.values, [1, 2]);
  }
}
