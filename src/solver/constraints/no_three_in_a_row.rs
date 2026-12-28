use super::{CandidateMode, Constraint, ConstraintBuilder, ConstraintDefinition, PeerMode, context::ConstraintCellPeersContext};
use crate::solver::{GridCheckResult, types::{CandidateGrid, CandidateSet}};
use crate::types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints};

#[derive(Clone, Debug)]
pub(crate) struct NoThreeInARowConstraint {
  pub(crate) triples: Vec<[CellPosition; 3]>,
  // For each cell, the other two cells in each triple containing it.
  pairs_by_cell: Vec<Vec<[CellPosition; 2]>>,
}

impl NoThreeInARowConstraint {
  /// An empty cell can already have a known parity, e.g. candidates {1, 3, 5}.
  pub(crate) fn parity(cell: CellPosition, grid: &Grid, candidates: &CandidateGrid) -> Option<u32> {
    let value = grid[cell.row][cell.col];
    if value != 0 {
      return Some(value % 2)
    }

    let mut values = candidates[cell.row][cell.col].into_iter();
    let parity = values.next()? % 2;
    values.all(|v| v % 2 == parity).then_some(parity)
  }
}

impl ConstraintDefinition for NoThreeInARowConstraint {
  fn check_grid_special_validity(&self, grid: &Grid, candidates: &CandidateGrid) -> GridCheckResult {
    for &cells in &self.triples {
      let [a, b, c] = cells.map(|cell| Self::parity(cell, grid, candidates));
      if a.is_some() && a == b && b == c {
        return GridCheckResult::unsolved(InvalidStateReason {
          state_type: InvalidStateType::AreaConstraint,
          area: Area::Adhoc(cells.to_vec()),
          values: vec![],
        })
      }
    }

    GridCheckResult::solved()
  }

  fn restrict_cell_special_candidates(&self, cell: &CellPosition, grid: &Grid, candidates: &mut CandidateSet) {
    for [a, b] in &self.pairs_by_cell[cell.to_index(grid.len())] {
      let x = grid[a.row][a.col];
      let y = grid[b.row][b.col];
      if x != 0 && y != 0 && x % 2 == y % 2 {
        candidates.retain(|value| value % 2 != x % 2);
      }
    }
  }

  // The triples constrain parity, not pairwise equality.
  fn region_areas(&self) -> Vec<Area> { vec![] }

  fn area_cells(&self, _area: &Area) -> Vec<CellPosition> { vec![] }

  fn cell_region_areas(&self, _cell: &CellPosition, _peer_mode: PeerMode, _candidate_mode: CandidateMode) -> Vec<Area> { vec![] }

  fn cell_peers(&self, _cell: &CellPosition, _ctx: &ConstraintCellPeersContext) -> Vec<CellPosition> { vec![] }
}

pub(crate) struct NoThreeInARowConstraintBuilder;

impl ConstraintBuilder for NoThreeInARowConstraintBuilder {
  fn from_input(&self, constraints: &SudokuConstraints) -> Option<Constraint> {
    if !constraints.no_three_in_a_row.unwrap_or_default() {
      return None
    }

    let size = constraints.grid_size;
    let mut triples = Vec::new();
    for line in 0..size {
      for start in 0..size - 2 {
        let indices = [start, start + 1, start + 2];
        triples.push(indices.map(|col| CellPosition::new(line, col)));
        triples.push(indices.map(|row| CellPosition::new(row, line)));
      }
    }

    let mut pairs_by_cell = vec![vec![]; size * size];
    for &[a, b, c] in &triples {
      pairs_by_cell[a.to_index(size)].push([b, c]);
      pairs_by_cell[b.to_index(size)].push([a, c]);
      pairs_by_cell[c.to_index(size)].push([a, b]);
    }

    Some(NoThreeInARowConstraint { triples, pairs_by_cell }.into())
  }
}

pub(crate) static NO_THREE_IN_A_ROW_CONSTRAINT_BUILDER: NoThreeInARowConstraintBuilder = NoThreeInARowConstraintBuilder;
