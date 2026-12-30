use crate::{
  solver::{
    constraints::{CandidateMode, Constraint, ConstraintBuilder, ConstraintDefinition, PeerMode, context::ConstraintCellPeersContext},
    types::{CandidateGrid, CandidateSet},
    GridCheckResult,
  },
  types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, RossiniDirection, RossiniSide, SudokuConstraints},
};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub(crate) struct RossiniEdge {
  pub(crate) cells: [CellPosition; 3],
  direction: Option<RossiniDirection>,
}

impl RossiniEdge {
  /// For each cell, find the digits supported by at least one legal triple.
  pub(crate) fn supported_candidates(&self, domains: [CandidateSet; 3]) -> [CandidateSet; 3] {
    let [first, middle, last] = domains;
    let mut supported = [CandidateSet::new(); 3];
    for b in middle {
      for a in first {
        if a == b {
          continue
        }
        for c in last {
          if c == a || c == b {
            continue
          }
          let valid = match self.direction {
            Some(RossiniDirection::Inward) => a < b && b < c,
            Some(RossiniDirection::Outward) => a > b && b > c,
            None => (a < b && c < b) || (a > b && c > b),
          };
          if valid {
            supported[0].insert(a);
            supported[1].insert(b);
            supported[2].insert(c);
          }
        }
      }
    }
    supported
  }

  pub(crate) fn domains(&self, grid: &Grid, candidates: &CandidateGrid) -> [CandidateSet; 3] {
    self.cells.map(|cell| {
      let value = grid[cell.row][cell.col];
      if value == 0 { candidates[cell.row][cell.col] } else { CandidateSet::from([value]) }
    })
  }
}

#[derive(Clone, Debug)]
pub(crate) struct RossiniConstraint {
  pub(crate) edges: Vec<RossiniEdge>,
  edges_by_cell: Vec<Vec<usize>>,
}

impl ConstraintDefinition for RossiniConstraint {
  fn check_grid_special_validity(&self, grid: &Grid, candidates: &CandidateGrid) -> GridCheckResult {
    for (index, edge) in self.edges.iter().enumerate() {
      if edge.supported_candidates(edge.domains(grid, candidates))[0].is_empty() {
        return GridCheckResult::unsolved(InvalidStateReason {
          state_type: InvalidStateType::AreaConstraint,
          area: Area::Rossini(index),
          values: edge.cells.iter().map(|cell| grid[cell.row][cell.col]).filter(|&value| value != 0).collect(),
        })
      }
    }
    GridCheckResult::solved()
  }

  // Every edge triple already shares a classic row or column.
  fn region_areas(&self) -> Vec<Area> { vec![] }

  fn area_cells(&self, area: &Area) -> Vec<CellPosition> {
    let Area::Rossini(index) = area else { return vec![] };
    self.edges[*index].cells.to_vec()
  }

  fn cell_region_areas(&self, _cell: &CellPosition, _peer_mode: PeerMode, _candidate_mode: CandidateMode) -> Vec<Area> { vec![] }

  fn restrict_cell_special_candidates(&self, cell: &CellPosition, grid: &Grid, candidates: &mut CandidateSet) {
    // The brute solver without logic needs pruning too. Use placed digits here;
    // the logical technique also sees the current candidates in the other cells.
    let full = CandidateSet::all_candidates(grid.len() as u32);
    for &index in &self.edges_by_cell[cell.to_index(grid.len())] {
      let edge = &self.edges[index];
      let position = edge.cells.iter().position(|other| other == cell).unwrap();
      let mut domains = edge.cells.map(|other| {
        let value = grid[other.row][other.col];
        if value == 0 { full } else { CandidateSet::from([value]) }
      });
      domains[position] = *candidates;
      *candidates = edge.supported_candidates(domains)[position];
      if candidates.is_empty() {
        break
      }
    }
  }

  fn cell_peers(&self, _cell: &CellPosition, _ctx: &ConstraintCellPeersContext) -> Vec<CellPosition> { vec![] }
}

pub(crate) struct RossiniConstraintBuilder;

impl ConstraintBuilder for RossiniConstraintBuilder {
  fn from_input(&self, constraints: &SudokuConstraints) -> Option<Constraint> {
    let arrows = constraints.rossini_arrows.as_ref()?;
    let directions: HashMap<_, _> = arrows.iter().map(|arrow| ((arrow.side, arrow.index), arrow.direction)).collect();
    let size = constraints.grid_size;
    let mut edges = Vec::with_capacity(size * 4);
    let mut edges_by_cell = vec![vec![]; size * size];
    for side in [RossiniSide::Top, RossiniSide::Bottom, RossiniSide::Left, RossiniSide::Right] {
      for index in 0..size {
        let cells = [0, 1, 2].map(|offset| match side {
          RossiniSide::Top => CellPosition::new(offset, index),
          RossiniSide::Bottom => CellPosition::new(size - 1 - offset, index),
          RossiniSide::Left => CellPosition::new(index, offset),
          RossiniSide::Right => CellPosition::new(index, size - 1 - offset),
        });
        for cell in cells {
          edges_by_cell[cell.to_index(size)].push(edges.len());
        }
        edges.push(RossiniEdge { cells, direction: directions.get(&(side, index)).copied() });
      }
    }
    Some(RossiniConstraint { edges, edges_by_cell }.into())
  }
}

pub(crate) static ROSSINI_CONSTRAINT_BUILDER: RossiniConstraintBuilder = RossiniConstraintBuilder;
