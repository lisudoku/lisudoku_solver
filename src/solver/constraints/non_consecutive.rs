use crate::{solver::{GridCheckResult, constraints::{CandidateMode, Constraint, ConstraintBuilder, ConstraintDefinition, PeerMode, context::ConstraintCellPeersContext}, types::{CandidateGrid, CandidateSet}}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints}};

#[derive(Clone, Default, Debug)]
pub(crate) struct NonConsecutiveConstraint {}

impl ConstraintDefinition for NonConsecutiveConstraint {
  fn check_grid_special_validity(&self, grid: &Grid, _candidates: &CandidateGrid) -> GridCheckResult {
    for cell in CellPosition::all_cells_in_grid_size(grid.len()) {
      let value = grid[cell.row][cell.col];
      if value == 0 {
        continue
      }

      for peer in cell.otrhogonal_neighbours(grid.len()) {
        let peer_value = grid[peer.row][peer.col];
        if peer_value == 0 {
          continue
        }
        if value.abs_diff(peer_value) == 1 {
          return GridCheckResult::unsolved(
            InvalidStateReason {
              state_type: InvalidStateType::CellInvalidValue,
              area: Area::Cell(cell.row, cell.col),
              values: vec![value],
            }
          )
        }
      }
    }

    GridCheckResult::solved()
  }

  fn region_areas(&self) -> Vec<Area> { vec![] }

  fn area_cells(&self, _area: &Area) -> Vec<CellPosition> { vec![] }

  fn cell_region_areas(&self, _cell: &CellPosition, _peer_mode: PeerMode, _candidate_mode: CandidateMode) -> Vec<Area> { vec![] }

  fn restrict_cell_special_candidates(&self, cell: &CellPosition, grid: &Grid, candidates: &mut CandidateSet) {
    for peer in cell.otrhogonal_neighbours(grid.len()) {
      let value = grid[peer.row][peer.col];
      if value != 0 {
        if value - 1 > 0 {
          candidates.remove(&(value - 1));
        }
        if value + 1 <= grid.len() as u32 {
          candidates.remove(&(value + 1));
        }
      }
    }
  }

  fn cell_peers(&self, _cell: &CellPosition, _ctx: &ConstraintCellPeersContext) -> Vec<CellPosition> {
    vec![]
  }
}

pub(crate) struct NonConsecutiveConstraintBuilder;

impl ConstraintBuilder for NonConsecutiveConstraintBuilder {
  fn from_input(&self, constraints: &SudokuConstraints) -> Option<Constraint> {
    if !constraints.non_consecutive.unwrap_or_default() {
      return None
    }

    Some(NonConsecutiveConstraint{}.into())
  }
}

pub(crate) static NON_CONSECUTIVE_CONSTRAINT_BUILDER: NonConsecutiveConstraintBuilder = NonConsecutiveConstraintBuilder;
