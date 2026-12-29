use super::{CandidateMode, Constraint, ConstraintBuilder, ConstraintDefinition, PeerMode, context::ConstraintCellPeersContext};
use crate::{
  solver::{GridCheckResult, types::{CandidateGrid, CandidateSet}},
  types::{Area, CellPosition, ConstraintError, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints, XvKind},
};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Relation {
  Sum(u32),
  NeitherSum,
  DifferenceAtLeast(u32),
}

impl Relation {
  pub(crate) fn accepts(self, a: u32, b: u32) -> bool {
    match self {
      Self::Sum(sum) => a != b && a + b == sum,
      Self::NeitherSum => a != b && !matches!(a + b, 5 | 10),
      Self::DifferenceAtLeast(minimum) => a.abs_diff(b) >= minimum,
    }
  }
}

type Edge = (CellPosition, CellPosition, Relation);

#[derive(Clone, Debug)]
pub(crate) struct PairConstraint {
  pub(crate) edges: Vec<Edge>,
  by_cell: Vec<Vec<(CellPosition, Relation)>>,
}

impl ConstraintDefinition for PairConstraint {
  fn check_grid_special_validity(&self, grid: &Grid, _: &CandidateGrid) -> GridCheckResult {
    for &(a, b, rule) in &self.edges {
      let (x, y) = (grid[a.row][a.col], grid[b.row][b.col]);
      if x != 0 && y != 0 && !rule.accepts(x, y) {
        return GridCheckResult::unsolved(InvalidStateReason {
          state_type: InvalidStateType::AreaConstraint,
          area: Area::Adhoc(vec![a, b]),
          values: vec![x, y],
        })
      }
    }
    GridCheckResult::solved()
  }

  fn restrict_cell_special_candidates(&self, cell: &CellPosition, grid: &Grid, candidates: &mut CandidateSet) {
    for &(other, rule) in &self.by_cell[cell.to_index(grid.len())] {
      let value = grid[other.row][other.col];
      if value != 0 {
        candidates.retain(|&n| rule.accepts(n, value));
      }
    }
  }

  // A line is not a house. Non-adjacent cells on it may repeat.
  fn region_areas(&self) -> Vec<Area> { vec![] }
  fn area_cells(&self, _: &Area) -> Vec<CellPosition> { vec![] }
  fn cell_region_areas(&self, _: &CellPosition, _: PeerMode, _: CandidateMode) -> Vec<Area> { vec![] }
  fn cell_peers(&self, _: &CellPosition, _: &ConstraintCellPeersContext) -> Vec<CellPosition> { vec![] }
}

pub(crate) fn validate(input: &SudokuConstraints) -> Result<(), ConstraintError> {
  let inside = |p: CellPosition| p.row < input.grid_size && p.col < input.grid_size;
  for clue in input.xv.iter().flatten() {
    let (a, b) = (clue.cell_1, clue.cell_2);
    if !inside(a) || !inside(b) || a.row.abs_diff(b.row) + a.col.abs_diff(b.col) != 1 {
      return Err(ConstraintError::InvalidValue { field: "xv", message: "Expected orthogonal neighbours" })
    }
  }
  for line in input.german_whispers.iter().flatten() {
    if line.len() < 2 || line.iter().any(|&p| !inside(p)) || line.windows(2).any(|pair| pair[0] == pair[1]) {
      return Err(ConstraintError::InvalidValue { field: "german_whispers", message: "Invalid whisper line" })
    }
  }
  Ok(())
}

pub(crate) struct PairConstraintBuilder;
pub(crate) static PAIR_CONSTRAINT_BUILDER: PairConstraintBuilder = PairConstraintBuilder;

impl ConstraintBuilder for PairConstraintBuilder {
  fn from_input(&self, input: &SudokuConstraints) -> Option<Constraint> {
    let size = input.grid_size;
    let mut edges = vec![];
    let mut marked = HashSet::new();
    for clue in input.xv.iter().flatten() {
      let (a, b) = (clue.cell_1, clue.cell_2);
      marked.insert((a.min(b), a.max(b)));
      edges.push((a, b, Relation::Sum(match clue.kind { XvKind::X => 10, XvKind::V => 5 })));
    }
    if input.xv_negative.unwrap_or_default() {
      for a in CellPosition::all_cells_in_grid_size(size) {
        for b in a.otrhogonal_neighbours(size) {
          if a < b && !marked.contains(&(a, b)) {
            edges.push((a, b, Relation::NeitherSum));
          }
        }
      }
    }
    for line in input.german_whispers.iter().flatten() {
      for pair in line.windows(2) {
        edges.push((pair[0], pair[1], Relation::DifferenceAtLeast(size.div_ceil(2) as u32)));
      }
    }
    if edges.is_empty() { return None }

    let mut by_cell = vec![vec![]; size * size];
    for &(a, b, rule) in &edges {
      by_cell[a.to_index(size)].push((b, rule));
      by_cell[b.to_index(size)].push((a, rule));
    }
    Some(PairConstraint { edges, by_cell }.into())
  }
}
