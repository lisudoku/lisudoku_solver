use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, killer_candidate_update::KillerCandidateUpdate}}, types::{Area, CellPosition, FixedNumber, KillerCage, Region, SudokuConstraints}};
use itertools::Itertools;

#[test]
fn killer_candidate_update_limits_single_cell_cage() {
  let constraints = SudokuConstraints::new(9)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(7),
          region: Region(vec![ CellPosition::new(8, 8) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = KillerCandidateUpdate.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::KillerCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(8, 8));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 1, 2, 3, 4, 5, 6 ]);
  assert_eq!(step.areas, vec![ Area::KillerCage(0) ]);
  assert!(solver.state.candidates[8][8].contains(&1));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[8][8];
  assert_eq!(final_candidates.len(), 1);
  assert!(!final_candidates.contains(&4));
}

#[test]
fn killer_candidate_update_skips_satisfied_single_cell_cage() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([ FixedNumber::new(0, 0, 5) ])
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(5),
          region: Region(vec![ CellPosition::new(0, 0) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = KillerCandidateUpdate.run(&solver);
  assert!(steps.is_empty());
}

#[test]
fn killer_candidate_update_limits_pair_cage() {
  let constraints = SudokuConstraints::new(9)
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(4),
          region: Region(vec![ CellPosition::new(0, 0), CellPosition::new(0, 1) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = KillerCandidateUpdate.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::KillerCandidateUpdate);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(0, 0) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 2, 4 ]);
  assert_eq!(step.areas, vec![ Area::KillerCage(0) ]);
  assert!(solver.state.candidates[0][0].contains(&4));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[0][0];
  assert_eq!(final_candidates.len(), 2);
  assert!(!final_candidates.contains(&4));

  let steps = KillerCandidateUpdate.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::KillerCandidateUpdate);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(0, 1) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 2, 4 ]);
}

#[test]
fn killer_candidate_update_limits_pair_cage_2() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers([ FixedNumber::new(0, 0, 1) ])
    .with_killer_cages(
      [
        KillerCage {
          sum: Some(4),
          region: Region(vec![ CellPosition::new(8, 0), CellPosition::new(8, 1) ]),
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = KillerCandidateUpdate.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();

  assert_eq!(step.technique_kind, TechniqueKind::KillerCandidateUpdate);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(8, 0) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 2, 4 ]);
  assert_eq!(step.areas, vec![ Area::KillerCage(0) ]);
  assert!(solver.state.candidates[8][0].contains(&2));
  solver.apply_step(&step);
  let final_candidates = &solver.state.candidates[8][0];
  assert_eq!(final_candidates.len(), 1);
  assert!(!final_candidates.contains(&2));

  let steps = KillerCandidateUpdate.run(&solver);
  assert!(!steps.is_empty());
  let step = steps.into_iter().next().unwrap();
  assert_eq!(step.technique_kind, TechniqueKind::KillerCandidateUpdate);
  assert_eq!(step.affected_cells, vec![ CellPosition::new(8, 1) ]);
  assert_eq!(step.values.iter().copied().collect_vec(), vec![ 2, 3, 4 ]);
  assert_eq!(step.areas, vec![ Area::KillerCage(0) ]);
}
#[test]
fn impossible_remaining_sum_cannot_underflow() {
  use crate::solver::logical::techniques::{TechniqueDefinition, killer_candidate_update::KillerCandidateUpdate};
  let mut solver = LogicalSolver::new(SudokuConstraints::new(4)
    .with_fixed_numbers([crate::types::FixedNumber::new(0, 0, 4)])
    .with_killer_cages([crate::types::KillerCage {
      region: crate::types::Region(vec![CellPosition::new(0, 0), CellPosition::new(0, 1)]),
      sum: Some(3),
    }]));
  solver.state.candidates = solver.state.compute_all_cell_candidates();
  solver.state.candidates_active = true;
  assert!(!KillerCandidateUpdate.run(&solver).is_empty());
}
