use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, palindrome_value::PalindromeValue}}, types::{Area, CellPosition, FixedNumber, Palindrome, SudokuConstraints}};

#[test]
fn palindrome_value_sets_mirrored_cells() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [FixedNumber::new(0, 0, 1), FixedNumber::new(0, 3, 2)]
    )
    .with_palindromes(
      [
        Palindrome(vec![
          CellPosition::new(0, 0), CellPosition::new(0, 1), CellPosition::new(0, 2),
          CellPosition::new(0, 3), CellPosition::new(0, 4),
        ])
      ]
    );
  let mut solver = LogicalSolver::new(constraints);

  let steps = PalindromeValue.run(&solver);
  assert_eq!(steps.len(), 2);

  let step = &steps[0];
  assert_eq!(step.technique_kind, TechniqueKind::PalindromeValue);
  assert_eq!(step.cells, vec![CellPosition::new(0, 4)]);
  assert_eq!(step.values, vec![1]);
  assert_eq!(step.areas, vec![ Area::Palindrome(0) ]);
  assert_eq!(solver.state.value_at(&CellPosition::new(0, 4)), 0);
  solver.apply_step(&step);
  assert_eq!(solver.state.value_at(&CellPosition::new(0, 4)), 1);

  let step = &steps[1];
  assert_eq!(step.technique_kind, TechniqueKind::PalindromeValue);
  assert_eq!(step.cells, vec![CellPosition::new(0, 1)]);
  assert_eq!(step.values, vec![2]);
  assert_eq!(step.areas, vec![ Area::Palindrome(0) ]);
  assert_eq!(solver.state.value_at(&CellPosition::new(0, 1)), 0);
  solver.apply_step(&step);
  assert_eq!(solver.state.value_at(&CellPosition::new(0, 1)), 2);
}
