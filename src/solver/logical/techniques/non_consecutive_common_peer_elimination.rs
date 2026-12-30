use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase};
use crate::solver::types::CandidateSet;
use crate::types::{CellPosition, SolutionStep};
use itertools::Itertools;
use std::collections::HashMap;

// If all of X's candidate cells within a region are covered by a cell (through adjacency) then
// that cell cannot contain X-1 or X+1

#[derive(Clone, Debug)]
pub(crate) struct NonConsecutiveCommonPeerElimination;

impl TechniqueDefinition for NonConsecutiveCommonPeerElimination {
  fn kind(&self) -> TechniqueKind { TechniqueKind::NonConsecutiveCommonPeerElimination }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active || solver.state.puzzle.non_consecutive().is_none() {
      return vec![]
    }

    for area in solver.state.puzzle.all_region_areas() {
      let value_cells: HashMap<u32, Vec<CellPosition>> = solver.state
        .compute_cells_by_value_in_area(&area, &solver.state.candidates)
        .filter(|(_, cells)| (2..=5).contains(&cells.len()))
        .collect();

      for (value, cells) in value_cells {
        let center_cells = Self::find_center_cells(&cells);

        if center_cells.is_empty() {
          continue
        }

        let mut values = vec![];
        if value > 1 {
          values.push(value - 1);
        }
        if value < solver.state.puzzle.grid_size as u32 {
          values.push(value + 1);
        }

        let affected_cells = solver.state.filter_cells_with_any_candidates(
          &center_cells,
          &CandidateSet::from_iter(values.clone()),
        );

        if affected_cells.is_empty() {
          continue
        }

        return vec![
          self.build_solution_step(
            cells,
            values,
            vec![ area ],
            affected_cells,
          )
        ]
      }
    }

    vec![]
  }
}

impl NonConsecutiveCommonPeerElimination {
  fn find_center_cells(cells: &Vec<CellPosition>) -> Vec<CellPosition> {
    if cells.len() == 2 && cells[0].is_orthogonally_adjacent_to(&cells[1]) {
      return cells.clone()
    }

    let row_counts = cells.iter().counts_by(|cell| cell.row);
    let col_counts = cells.iter().counts_by(|cell| cell.col);

    if row_counts.len() > 3 || col_counts.len() > 3 {
      return vec![]
    }

    let center_row = if Self::contains_two_adjacent_coordinates(row_counts.keys().collect_vec()) {
      *row_counts.iter().max_by_key(|&(_, &count)| count).unwrap().0
    } else {
      row_counts.keys().sum::<usize>() / row_counts.len()
    };
    let center_col = if Self::contains_two_adjacent_coordinates(col_counts.keys().collect_vec()) {
      *col_counts.iter().max_by_key(|&(_, &count)| count).unwrap().0
    } else {
      col_counts.keys().sum::<usize>() / col_counts.len()
    };

    let center_cell = CellPosition::new(center_row, center_col);

    // Check that all cells are covered by center cell
    if !cells.iter().all(|cell| cell.is_orthogonally_adjacent_to(&center_cell)) {
      return vec![]
    }

    vec![ center_cell ]
  }

  fn contains_two_adjacent_coordinates(coords: Vec<&usize>) -> bool {
    if coords.len() != 2 {
      return false
    }

    coords[0].abs_diff(*coords[1]) == 1
  }
}
