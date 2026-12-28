use crate::solver::brute::BruteSolver;
use crate::types::{Grid, SudokuConstraints};

#[test]
fn no_three_in_a_row_selects_one_of_29_classic_solutions() {
  let classic = SudokuConstraints::new(6).with_fixed_numbers_grid_string("
    003000
    406000
    000000
    001200
    300002
    600300
  ");
  let expected = Grid::from_string("
    123456
    456123
    234561
    561234
    345612
    612345
  ");
  let classic_result = BruteSolver::new(classic.clone()).with_solution_limit(30).solve();
  assert_eq!(classic_result.solution_count, 29);

  let constraints = classic.with_no_three_in_a_row();
  for mut solver in [BruteSolver::new(constraints.clone()), BruteSolver::new(constraints).with_logic()] {
    let result = solver.solve();
    assert_eq!(result.solution_count, 1);
    assert_eq!(result.solution.unwrap(), expected);
  }
}

#[test]
fn rejects_a_triple_in_the_givens_even_when_there_is_nothing_to_search() {
  for first_row in ["123465", "023465"] {
    let grid = Grid::from_string(&format!("{first_row} 465123 234651 651234 346512 512346"));
    let constraints = SudokuConstraints::new(6).with_fixed_numbers_grid(&grid).with_no_three_in_a_row();

    for mut solver in [BruteSolver::new(constraints.clone()), BruteSolver::new(constraints).with_logic()] {
      let result = solver.solve();
      assert_eq!(result.solution_count, 0);
      assert_eq!(result.solution, None);
    }
  }
}
