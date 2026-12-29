use crate::{
  solver::logical::{LogicalSolver, techniques::{TechniqueKind, TechniqueDefinition, equal_cells::EqualCells}},
  types::{Arrow, CellPosition, FixedNumber, SudokuConstraints},
};

fn example(link: bool) -> LogicalSolver {
  let p = CellPosition::new;
  let mut arrows = vec![Arrow {
    circle_cells: vec![p(1, 2)],
    arrow_cells: vec![p(0, 3), p(0, 4), p(0, 5)],
  }];
  if link {
    arrows.push(Arrow { circle_cells: vec![p(2, 3)], arrow_cells: vec![p(3, 2)] });
  }
  let c = SudokuConstraints::new(9).with_arrows(arrows).with_fixed_numbers([FixedNumber::new(2, 4, 5)]);
  let mut solver = LogicalSolver::new(c).with_techniques([
    TechniqueKind::CandidateInitialization, TechniqueKind::ArrowCandidateUpdate,
  ]);
  solver.solve();
  solver
}

#[test]
fn equal_cells_intersect_both_candidate_sets_in_issue_126() {
  let mut solver = example(true);
  let steps = EqualCells.run(&solver);
  assert_eq!(steps.len(), 1);
  assert_eq!(steps[0].cells, vec![CellPosition::new(1, 2), CellPosition::new(2, 5)]);
  assert_eq!(steps[0].values, vec![1, 2, 3, 4]);
  solver.apply_step(&steps[0]);
  assert_eq!(solver.state.candidates[2][5].into_iter().collect::<Vec<_>>(), vec![6, 7, 8, 9]);
  solver.state.candidates[2][5].remove(&8);
  let reverse = EqualCells.run(&solver);
  assert_eq!(reverse[0].affected_cells, vec![CellPosition::new(1, 2)]);
  assert_eq!(reverse[0].values, vec![8]);
}

#[test]
fn multiple_possible_positions_prevent_the_inference() {
  assert!(EqualCells.run(&example(false)).is_empty());
}
// The complete puzzle linked in #126, with one-based row and column coordinates.
#[test]
fn equal_cells_solve_the_full_arrow_example_without_forcing_chains() {
  use crate::types::{Grid, SolutionType};
  let cell = |rc: usize| CellPosition::new(rc / 10 - 1, rc % 10 - 1);
  let arrows = [
    (13, vec![24, 25, 26]),
    (19, vec![28, 38, 48]),
    (27, vec![36, 45, 56]),
    (32, vec![21, 12]),
    (34, vec![43]),
    (42, vec![53, 63]),
    (68, vec![57, 47]),
    (76, vec![67]),
    (78, vec![89, 98]),
    (83, vec![74, 65, 54]),
    (91, vec![82, 72, 62]),
    (97, vec![86, 85, 84]),
  ].into_iter().map(|(circle, path)| Arrow {
    circle_cells: vec![cell(circle)],
    arrow_cells: path.into_iter().map(cell).collect(),
  });
  let constraints = SudokuConstraints::new(9).with_arrows(arrows).with_fixed_numbers([
    FixedNumber::new(2, 4, 5), FixedNumber::new(4, 1, 7),
    FixedNumber::new(4, 7, 8), FixedNumber::new(6, 4, 8),
  ]);
  let result = LogicalSolver::new(constraints)
    .without_techniques([TechniqueKind::NishioForcingChain]).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert!(result.steps.iter().any(|s| s.technique_kind == TechniqueKind::EqualCells));
  assert_eq!(result.solution.unwrap(), Grid::from_string("
    156974238
    487123956
    293856417
    368719524
    574362189
    912548763
    645287391
    829431675
    731695842
  "));
}
