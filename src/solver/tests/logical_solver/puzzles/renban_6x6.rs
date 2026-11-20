use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::TechniqueKind}, types::{CellPosition, FixedNumber, Grid, Renban, SolutionType, SudokuConstraints}};

// https://logicmastersindia.com/live/?contest=SM202403
#[test]
fn solves_renban_6x6_sm_2024_puzzle() {
  let constraints = SudokuConstraints::new(6)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 5, 1),
        FixedNumber::new(1, 4, 6),
        FixedNumber::new(3, 4, 2),
        FixedNumber::new(5, 0, 4),
      ]
    )
    .with_renbans(
      [
        Renban(vec![
          CellPosition::new(0, 0),
          CellPosition::new(1, 1),
          CellPosition::new(2, 1),
        ]),
        Renban(vec![
          CellPosition::new(0, 1),
          CellPosition::new(1, 2),
        ]),
        Renban(vec![
          CellPosition::new(0, 4),
          CellPosition::new(1, 3),
        ]),
        Renban(vec![
          CellPosition::new(2, 0),
          CellPosition::new(3, 0),
        ]),
        Renban(vec![
          CellPosition::new(3, 3),
          CellPosition::new(2, 2),
          CellPosition::new(3, 2),
          CellPosition::new(4, 3),
          CellPosition::new(5, 4),
          CellPosition::new(5, 3),
        ]),
        Renban(vec![
          CellPosition::new(3, 5),
          CellPosition::new(2, 5),
          CellPosition::new(2, 4),
          CellPosition::new(2, 3),
          CellPosition::new(3, 4),
        ]),
        Renban(vec![
          CellPosition::new(4, 0),
          CellPosition::new(3, 1),
          CellPosition::new(4, 2),
          CellPosition::new(5, 1),
        ]),
        Renban(vec![
          CellPosition::new(4, 4),
          CellPosition::new(5, 5),
          CellPosition::new(4, 5),
        ]),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 3, 5, 6, 2, 4, 1 ],
      vec![ 1, 2, 4, 3, 6, 5 ],
      vec![ 6, 1, 2, 5, 3, 4 ],
      vec![ 5, 4, 3, 1, 2, 6 ],
      vec![ 2, 6, 5, 4, 1, 3 ],
      vec![ 4, 3, 1, 6, 5, 2 ],
    ])
  );
  let technique_kinds: Vec<_> = result.steps.iter().map(|step| step.technique_kind).collect();
  assert!(technique_kinds.contains(&TechniqueKind::RenbanCandidateUpdate));
  assert!(!technique_kinds.contains(&TechniqueKind::NishioForcingChain));
  insta::assert_yaml_snapshot!(result.steps);
}

// https://logicmastersindia.com/live/main?contest=SM202403 IB puzzle 15
#[test]
fn solves_renban_6x6_sm_2024_ib_puzzle_15() {
  let constraints = SudokuConstraints::new(6)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 1, 1), FixedNumber::new(0, 4, 2), FixedNumber::new(1, 0, 5),
        FixedNumber::new(1, 3, 1), FixedNumber::new(1, 5, 4), FixedNumber::new(2, 4, 5),
        FixedNumber::new(3, 1, 5), FixedNumber::new(4, 0, 3), FixedNumber::new(4, 2, 5),
        // Note: commenting these to make original puzzle harder to actually need renban technique
        // FixedNumber::new(4, 5, 1), FixedNumber::new(5, 1, 4), FixedNumber::new(5, 4, 3),
      ]
    )
    .with_renbans(
      [
        Renban(vec![
          CellPosition::new(0, 2), CellPosition::new(1, 1), CellPosition::new(2, 0),
        ]),
        Renban(vec![
          CellPosition::new(0, 5), CellPosition::new(1, 4), CellPosition::new(2, 3),
          CellPosition::new(3, 2), CellPosition::new(4, 1), CellPosition::new(5, 0),
        ]),
        Renban(vec![
          CellPosition::new(3, 5), CellPosition::new(4, 4), CellPosition::new(5, 3),
        ]),
      ]
    );
  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 6, 1, 4, 3, 2, 5 ],
      vec![ 5, 3, 2, 1, 6, 4 ],
      vec![ 2, 6, 1, 4, 5, 3 ],
      vec![ 4, 5, 3, 2, 1, 6 ],
      vec![ 3, 2, 5, 6, 4, 1 ],
      vec![ 1, 4, 6, 5, 3, 2 ],
    ])
  );
  let technique_kinds: Vec<_> = result.steps.iter().map(|step| step.technique_kind).collect();
  assert!(technique_kinds.contains(&TechniqueKind::RenbanCandidateUpdate));
  assert!(!technique_kinds.contains(&TechniqueKind::NishioForcingChain));
  insta::assert_yaml_snapshot!(result.steps);
}
