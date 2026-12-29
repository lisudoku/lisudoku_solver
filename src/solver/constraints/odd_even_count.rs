use crate::solver::GridCheckResult;
use crate::solver::constraints::{CandidateMode, Constraint, ConstraintBuilder, ConstraintDefinition, PeerMode};
use crate::solver::constraints::context::ConstraintCellPeersContext;
use crate::solver::types::{CandidateGrid, CandidateSet};
use crate::types::{Area, CellPosition, Grid, InvalidStateReason, InvalidStateType, SudokuConstraints};

#[derive(Clone, Debug)]
pub(crate) struct OddEvenCountConstraint {
  pub(crate) circles: Vec<Circle>,
  circles_by_cell: Vec<Vec<usize>>,
}

#[derive(Clone, Debug)]
pub(crate) struct Circle {
  pub(crate) center: CellPosition,
  pub(crate) neighbours: Vec<CellPosition>,
}

pub(crate) fn forced_parity(digits: CandidateSet) -> Option<usize> {
  let mut values = digits.into_iter();
  let parity = values.next()? % 2;
  values.all(|digit| digit % 2 == parity).then_some(parity as usize)
}

impl Circle {
  /// Return the possible center digits and the digits allowed in any neighbour
  /// whose parity is still undecided. Without pencil marks, use only filled cells.
  pub(crate) fn supported(&self, grid: &Grid, candidates: Option<&CandidateGrid>) -> (CandidateSet, CandidateSet) {
    let mut forced = [0, 0];
    let mut undecided = 0;
    for &CellPosition { row, col } in &self.neighbours {
      let value = grid[row][col];
      if value != 0 {
        forced[(value % 2) as usize] += 1;
        continue
      }
      if let Some(marks) = candidates {
        let digits = marks[row][col];
        if digits.is_empty() {
          return (CandidateSet::new(), CandidateSet::new())
        }
        if let Some(parity) = forced_parity(digits) {
          forced[parity] += 1;
          continue
        }
      }
      undecided += 1;
    }

    let CellPosition { row, col } = self.center;
    let mut digits = match (grid[row][col], candidates) {
      (0, Some(marks)) => marks[row][col],
      (0, None) => CandidateSet::all_candidates(grid.len() as u32),
      (value, _) => CandidateSet::from([value]),
    };

    // Each undecided neighbour can supply either parity. Keep a parity if
    // at least one possible center value leaves room for it.
    let mut allowed = CandidateSet::new();
    let parities = [CandidateSet::from([2, 4, 6, 8]), CandidateSet::from([1, 3, 5, 7, 9])];
    digits.retain(|&digit| {
      let parity = (digit % 2) as usize;
      let min = forced[parity];
      let max = min + undecided;
      if digit < min || digit > max {
        return false
      }
      if digit > min {
        allowed = allowed.union(&parities[parity]);
      }
      if digit < max {
        allowed = allowed.union(&parities[1 - parity]);
      }
      true
    });
    (digits, allowed)
  }
}

impl ConstraintDefinition for OddEvenCountConstraint {
  fn check_grid_special_validity(&self, grid: &Grid, candidates: &CandidateGrid) -> GridCheckResult {
    for circle in &self.circles {
      if circle.supported(grid, Some(candidates)).0.is_empty() {
        let CellPosition { row, col } = circle.center;
        return GridCheckResult::unsolved(InvalidStateReason {
          state_type: InvalidStateType::AreaConstraint,
          area: Area::Cell(row, col),
          values: vec![],
        })
      }
    }
    GridCheckResult::solved()
  }

  fn restrict_cell_special_candidates(&self, cell: &CellPosition, grid: &Grid, candidates: &mut CandidateSet) {
    for &index in &self.circles_by_cell[cell.to_index(grid.len())] {
      let circle = &self.circles[index];
      let (centers, neighbours) = circle.supported(grid, None);
      let allowed = if *cell == circle.center { centers } else { neighbours };
      *candidates = candidates.intersection(&allowed);
    }
  }

  // Sharing a counting clue does not imply that digits must be different.
  fn region_areas(&self) -> Vec<Area> { vec![] }
  fn area_cells(&self, _area: &Area) -> Vec<CellPosition> { vec![] }
  fn cell_region_areas(&self, _cell: &CellPosition, _peer_mode: PeerMode, _candidate_mode: CandidateMode) -> Vec<Area> { vec![] }
  fn cell_peers(&self, _cell: &CellPosition, _ctx: &ConstraintCellPeersContext) -> Vec<CellPosition> { vec![] }
}

pub(crate) struct OddEvenCountConstraintBuilder;

impl ConstraintBuilder for OddEvenCountConstraintBuilder {
  fn from_input(&self, input: &SudokuConstraints) -> Option<Constraint> {
    let cells = input.odd_even_count_cells.as_ref().filter(|cells| !cells.is_empty())?;
    let size = input.grid_size;
    let mut circles_by_cell = vec![vec![]; size * size];
    let circles = cells.iter().enumerate().map(|(index, &center)| {
      let neighbours: Vec<_> = CellPosition::all_cells_in_grid_size(size)
        .filter(|pos| pos.row.abs_diff(center.row).max(pos.col.abs_diff(center.col)) == 1)
        .collect();
      circles_by_cell[center.to_index(size)].push(index);
      for pos in &neighbours {
        circles_by_cell[pos.to_index(size)].push(index);
      }
      Circle { center, neighbours }
    }).collect();

    Some(OddEvenCountConstraint { circles, circles_by_cell }.into())
  }
}

pub(crate) static ODD_EVEN_COUNT_CONSTRAINT_BUILDER: OddEvenCountConstraintBuilder = OddEvenCountConstraintBuilder;
