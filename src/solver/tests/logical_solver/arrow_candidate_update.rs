use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, arrow_candidate_update::ArrowCandidateUpdate, candidate_initialization::CandidateInitialization}}, types::{Area, Arrow, CellPosition, FixedNumber, SudokuConstraints}};
use itertools::Itertools;

#[test]
fn arrow_candidate_update_eliminates_simple_arrow_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_arrows(
      [
        Arrow {
          arrow_cells: vec![ CellPosition::new(0, 0), CellPosition::new(0, 1) ],
          circle_cells: vec![ CellPosition::new(0, 2) ],
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = ArrowCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 3);

  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(0, 0));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[0][0].contains(&9));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[0][0].contains(&9));
  assert_eq!(solver.state.candidates[0][0].len(), 8);

  let step = &steps[1];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(0, 1));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[0][1].contains(&9));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[0][1].contains(&9));
  assert_eq!(solver.state.candidates[0][1].len(), 8);

  let step = &steps[2];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(0, 2));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![1, 2]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[0][2].contains(&1));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[0][2].contains(&1));
  assert_eq!(solver.state.candidates[0][2].len(), 7);
}

#[test]
fn arrow_candidate_update_uses_fixed_circle() {
  let constraints = SudokuConstraints::new(6)
    .with_fixed_numbers(
      [ FixedNumber::new(1, 4, 2) ]
    )
    .with_arrows(
      [
        Arrow {
          arrow_cells: vec![ CellPosition::new(1, 2), CellPosition::new(2, 3) ],
          circle_cells: vec![ CellPosition::new(1, 4) ],
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = ArrowCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 2);

  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(1, 2));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![3, 4, 5, 6]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[1][2].contains(&3));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[1][2].contains(&3));
  assert_eq!(solver.state.candidates[1][2].len(), 1);

  let step = &steps[1];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(2, 3));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![2, 3, 4, 5, 6]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[2][3].contains(&2));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[2][3].contains(&2));
  assert_eq!(solver.state.candidates[2][3].len(), 1);
}

#[test]
fn arrow_candidate_update_handles_horizontal_two_cell_circle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [ FixedNumber::new(6, 6, 5), FixedNumber::new(7, 7, 9) ]
    )
    .with_arrows(
      [
        Arrow {
          arrow_cells: vec![
            CellPosition::new(2, 2), CellPosition::new(3, 3), CellPosition::new(4, 4),
            CellPosition::new(5, 5), CellPosition::new(6, 6), CellPosition::new(7, 7),
          ],
          circle_cells: vec![ CellPosition::new(1, 1), CellPosition::new(1, 0) ], // reversed!
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = ArrowCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 1);

  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(1, 0));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![1, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[1][0].contains(&5));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[1][0].contains(&5));
  assert_eq!(solver.state.candidates[1][0].len(), 3);
}

#[test]
fn arrow_candidate_update_handles_vertical_two_cell_circle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [ FixedNumber::new(3, 0, 1) ]
    )
    .with_arrows(
      [
        Arrow {
          circle_cells: vec![ CellPosition::new(3, 2), CellPosition::new(4, 2) ],
          arrow_cells: vec![
            CellPosition::new(4, 3), CellPosition::new(5, 3), CellPosition::new(5, 4),
            CellPosition::new(6, 5),
          ],
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = ArrowCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 1);

  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(3, 2));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![4, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[3][2].contains(&4));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[3][2].contains(&4));
  assert_eq!(solver.state.candidates[3][2].len(), 2);
}

#[test]
fn arrow_candidate_update_eliminates_long_arrow_candidates() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [ FixedNumber::new(0, 3, 1), FixedNumber::new(5, 8, 1) ]
    )
    .with_arrows(
      [
        Arrow {
          arrow_cells: vec![
            CellPosition::new(1, 1), CellPosition::new(2, 2), CellPosition::new(3, 3),
            CellPosition::new(4, 4), CellPosition::new(5, 5),
          ],
          circle_cells: vec![ CellPosition::new(0, 0) ],
        },
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = ArrowCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 6);

  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(1, 1));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![3, 4, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[1][1].contains(&3));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[1][1].contains(&3));
  assert_eq!(solver.state.candidates[1][1].len(), 2);

  let step = &steps[1];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(2, 2));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![3, 4, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[2][2].contains(&3));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[2][2].contains(&3));
  assert_eq!(solver.state.candidates[2][2].len(), 2);

  let step = &steps[2];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(3, 3));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![4, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[3][3].contains(&4));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[3][3].contains(&4));
  assert_eq!(solver.state.candidates[3][3].len(), 2);
  
  let step = &steps[3];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(4, 4));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![2, 3, 4, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[4][4].contains(&2));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[4][4].contains(&2));
  assert_eq!(solver.state.candidates[4][4].len(), 1);

  let step = &steps[4];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(5, 5));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![4, 5, 6, 7, 8, 9]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[5][5].contains(&4));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[5][5].contains(&4));
  assert_eq!(solver.state.candidates[5][5].len(), 2);

  let step = &steps[5];
  assert_eq!(step.technique_kind, TechniqueKind::ArrowCandidateUpdate);
  assert_eq!(step.affected_cells[0], CellPosition::new(0, 0));
  assert_eq!(step.values.iter().copied().collect_vec(), vec![2, 3, 4, 5, 6, 7, 8]);
  assert_eq!(step.areas, vec![ Area::Arrow(0) ]);
  assert!(solver.state.candidates[0][0].contains(&8));
  solver.apply_step(&step);
  assert!(!solver.state.candidates[0][0].contains(&8));
  assert_eq!(solver.state.candidates[0][0].len(), 1);
}
