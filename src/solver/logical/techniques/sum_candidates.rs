use crate::solver::logical::logical_solver::LogicalSolver;
use crate::types::CellPosition;
use super::combinations::cell_combination_logic::CellCombinationLogic;
use super::combinations::cell_combinations_runner::{CellCombinationsRunner, State};

impl LogicalSolver {
  /// Tries value combinations in `cells` and returns the list of values that cannot appear in any valid sum.
  pub(crate) fn detect_invalid_sum_candidates(&self, cells: &[CellPosition], sum: u32) -> Vec<(CellPosition, Vec<u32>)> {
    let mut combinations_runner = CellCombinationsRunner::new(
      &self, Box::new(SumCombinationsLogic::new(cells, sum))
    );
    let (valid_candidates, _) = combinations_runner.run();
    self.cell_candidates_diff(cells, &valid_candidates)
  }
}

struct SumCombinationsLogic<'a> {
  sum_left: u32,
  cells: &'a [CellPosition],
}

impl SumCombinationsLogic<'_> {
  pub(crate) fn new<'a>(cells: &'a [CellPosition], sum: u32) -> SumCombinationsLogic<'a> {
    SumCombinationsLogic {
      cells,
      sum_left: sum,
    }
  }
}

impl CellCombinationLogic for SumCombinationsLogic<'_> {
  fn cells(&self) -> Vec<CellPosition> {
    self.cells.to_vec()
  }

  fn is_value_valid_candidate_in_cell(&self, runner: &CellCombinationsRunner, value: u32, index: usize) -> bool {
    // Across multiple houses, non-peer cells can take the same value.
    let Some(remaining) = self.sum_left.checked_sub(value) else { return false };
    let cells_left = (runner.cells.len() - index - 1) as u32;
    (cells_left..=cells_left * runner.solver.state.puzzle.grid_size as u32).contains(&remaining)
  }

  fn should_check_value_conflict(&self) -> bool { true }

  fn advance_state(&mut self, _state: &mut State, value: u32, _index: usize) {
    self.sum_left -= value;
  }

  fn restore_state(&mut self, _state: &mut State, value: u32, _index: usize) {
    self.sum_left += value;
  }
}
