use crate::{solver::{GridCheckResult, constraints::{CandidateMode, Constraint, ConstraintBuilder, ConstraintDefinition, PeerMode, context::{ConstraintCellPeersContext}}, types::{CandidateGrid, CandidateSet}}, types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, KropkiDot, SudokuConstraints}};
use itertools::Itertools;
use std::{collections::HashSet, mem::swap};

#[derive(Clone, Default, Debug)]
pub(crate) struct KropkiConstraint {
  pub(crate) kropki_dots: Vec<KropkiDot>,
  kropki_dots_by_cell: Vec<Vec<Vec<usize>>>,
}

impl ConstraintDefinition for KropkiConstraint {
  fn check_grid_special_validity(&self, grid: &Grid, _candidates: &CandidateGrid) -> GridCheckResult {
    for kropki_dot_index in 0..self.kropki_dots.len() {
      let kropki_dot = &self.kropki_dots[kropki_dot_index];
      let KropkiDot { dot_type: _, cell_1, cell_2 } = kropki_dot;
      let mut value1 = grid[cell_1.row][cell_1.col];
      let mut value2 = grid[cell_2.row][cell_2.col];
      if value1 > value2 {
        swap(&mut value1, &mut value2);
      }

      if value1 != 0 && !kropki_dot.check_values(value1, value2) {
        return GridCheckResult::unsolved(
          InvalidStateReason {
            state_type: InvalidStateType::AreaConstraint,
            area: Area::KropkiDot(kropki_dot_index),
            values: vec![],
          }
        )
      }
    }

    GridCheckResult::solved()
  }

  fn region_areas(&self) -> Vec<Area> {
    // We don't consider them areas in general. For example, no point in looking for hidden singles
    // or other techniques within kropki dot areas.
    vec![]
  }

  fn area_cells(&self, area: &Area) -> Vec<CellPosition> {
    let Area::KropkiDot(kropki_dot_index) = area else { return vec![] };

    let kropki_dot = &self.kropki_dots[*kropki_dot_index];
    vec![kropki_dot.cell_1, kropki_dot.cell_2]
  }

  // Even though we don't consider kropki dots areas, this can be useful to
  // find all dots that affect a cell.
  fn cell_region_areas(&self, cell: &CellPosition, peer_mode: PeerMode, candidate_mode: CandidateMode) -> Vec<Area> {
    if peer_mode == PeerMode::Classic || candidate_mode == CandidateMode::Simple {
      return vec![]
    }

    self.kropki_dots_by_cell[cell.row][cell.col].iter().map(|&kropki_dot_index|
      Area::KropkiDot(kropki_dot_index)
    ).collect()
  }

  fn restrict_cell_special_candidates(&self, _cell: &CellPosition, _grid: &Grid, _candidates: &mut CandidateSet) {
    // Do not enforce candidates directly, use an explicit techniques for that
  }

  fn cell_peers(&self, _cell: &CellPosition, _ctx: &ConstraintCellPeersContext) -> Vec<CellPosition> { vec![] }
}

pub(crate) struct KropkiConstraintBuilder;

impl ConstraintBuilder for KropkiConstraintBuilder {
  fn from_input(&self, constraints: &SudokuConstraints) -> Option<Constraint> {
    let negative = constraints.negative_dot_type();
    let diagonal = constraints.diagonal_nonconsecutive.unwrap_or_default();
    if constraints.kropki_dots.is_none() && negative.is_none() && !diagonal {
      return None
    }

    let mut kropki_dots = constraints.kropki_dots.clone().unwrap_or_default();
    let mut kropki_dots_by_cell = vec![ vec![ vec![]; constraints.grid_size ]; constraints.grid_size ];
    for (index, kropki_dot) in kropki_dots.iter().enumerate() {
      let KropkiDot { dot_type: _, cell_1, cell_2 } = kropki_dot;
      kropki_dots_by_cell[cell_1.row][cell_1.col].push(index);
      kropki_dots_by_cell[cell_2.row][cell_2.col].push(index);
    }

    // If the kropki negative flag is set, explicitly build the negative kropki dots
    if let Some(dot_type) = negative {
      for cell in CellPosition::all_cells_in_grid_size(constraints.grid_size) {
        let adjacent_cells: HashSet<CellPosition> = cell.otrhogonal_neighbours(constraints.grid_size).into_iter().collect();
        let dot_cells: HashSet<CellPosition> = kropki_dots_by_cell[cell.row][cell.col].iter()
          .map(|&kropki_dot_index| {
            let kropki_dot = &kropki_dots[kropki_dot_index];
            let other_cell = kropki_dot.other_cell(&cell);
            other_cell
          })
          .collect();
        let negative_cells: HashSet<CellPosition> = adjacent_cells.difference(&dot_cells).copied().collect();
        for negative_cell in negative_cells.into_iter().sorted() {
          let kropki_dot_index = kropki_dots.len();
          kropki_dots_by_cell[cell.row][cell.col].push(kropki_dot_index);
          kropki_dots_by_cell[negative_cell.row][negative_cell.col].push(kropki_dot_index);
          kropki_dots.push(KropkiDot {
            dot_type,
            cell_1: cell,
            cell_2: negative_cell,
          })
        }
      }
    }

    // Downward diagonals cover each neighbouring pair exactly once.
    if diagonal {
      for row in 1..constraints.grid_size {
        for col in 1..constraints.grid_size {
          for (a, b) in [(col - 1, col), (col, col - 1)] {
            let index = kropki_dots.len();
            kropki_dots_by_cell[row - 1][a].push(index);
            kropki_dots_by_cell[row][b].push(index);
            kropki_dots.push(KropkiDot {
              dot_type: crate::types::KropkiDotType::NegativeConsecutive,
              cell_1: CellPosition::new(row - 1, a),
              cell_2: CellPosition::new(row, b),
            });
          }
        }
      }
    }

    Some(KropkiConstraint{
      kropki_dots,
      kropki_dots_by_cell,
    }.into())
  }
}

pub(crate) static KROPKI_CONSTRAINT_BUILDER: KropkiConstraintBuilder = KropkiConstraintBuilder;
