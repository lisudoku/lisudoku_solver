use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, candidate_initialization::CandidateInitialization, renban_candidate_update::RenbanCandidateUpdate}}, types::{Area, CellPosition, FixedNumber, Renban, SudokuConstraints}};
use itertools::Itertools;

#[test]
fn  renban_candidate_update_limits_values_to_consecutive_range_in_area() {
  let renbans = vec![
    Renban(vec![
      CellPosition::new(0, 0), CellPosition::new(0, 1),
      CellPosition::new(0, 2), CellPosition::new(1, 2),
    ])
  ];
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [FixedNumber::new(1, 1, 4)]
    )
    .with_renbans(renbans.clone());
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = RenbanCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 4);

  for (index, step) in steps.into_iter().enumerate() {
    assert_eq!(step.technique_kind, TechniqueKind::RenbanCandidateUpdate);
    let cell = renbans[0][index];
    assert_eq!(step.affected_cells, vec![cell]);
    assert_eq!(step.values.iter().copied().collect_vec(), vec![1, 2, 3]);
    assert_eq!(step.areas, vec![ Area::Renban(0) ]);
    assert!(solver.state.candidates[cell.row][cell.col].contains(&3));
    solver.apply_step(&step);
    assert!(!solver.state.candidates[cell.row][cell.col].contains(&3));
    assert_eq!(solver.state.candidates[cell.row][cell.col].len(), 5);
  }
}

#[test]
fn renban_candidate_update_limits_values_with_fixed_digit() {
  let renbans = vec![
    Renban(vec![
      CellPosition::new(0, 0), CellPosition::new(0, 1),
      CellPosition::new(0, 2), CellPosition::new(1, 2),
    ])
  ];
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [FixedNumber::new(0, 0, 5)]
    )
    .with_renbans(renbans.clone());
  let mut solver = LogicalSolver::new(constraints);

  solver.apply_step(&mut CandidateInitialization.run(&solver).first().unwrap());
  let steps = RenbanCandidateUpdate.run(&solver);
  assert_eq!(steps.len(), 3);

  for (index, step) in steps.into_iter().enumerate() {
    assert_eq!(step.technique_kind, TechniqueKind::RenbanCandidateUpdate);
    let cell = renbans[0][index + 1];
    assert_eq!(step.affected_cells, vec![cell]);
    assert_eq!(step.values.iter().copied().collect_vec(), vec![1, 9]);
    assert_eq!(step.areas, vec![ Area::Renban(0) ]);
    assert!(solver.state.candidates[cell.row][cell.col].contains(&9));
    solver.apply_step(&step);
    assert!(!solver.state.candidates[cell.row][cell.col].contains(&9));
    assert_eq!(solver.state.candidates[cell.row][cell.col].len(), 6);
  }
}
