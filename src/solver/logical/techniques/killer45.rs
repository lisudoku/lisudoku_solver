use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}}, types::{Area, CellPosition, SolutionStep}};
use std::collections::{HashSet, VecDeque};
use std::mem::discriminant;

// Each disjoint house contributes 1 + ... + grid_size to the total.
// Subtract known sums and check the candidates of the remaining cells.

const MAX_REMAINDER: u32 = 3;

#[derive(Clone, Debug)]
pub(crate) struct Killer45;

impl TechniqueDefinition for Killer45 {
  fn kind(&self) -> TechniqueKind { TechniqueKind::Killer45 }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active {
      // TODO: could make it work without candidates for cases with 1 candidate left
      return vec![]
    }

    let Some(constraint) = solver.state.puzzle.killer() else { return vec![] };
    if constraint.killer_cages.is_empty() {
      return vec![]
    }

    let puzzle = &solver.state.puzzle;
    let size = puzzle.grid_size;
    // The largest supported grid has 81 cells. Keep one bit per cell so that
    // testing a cage against a group of houses needs no allocation.
    let bit = |cell: CellPosition| 1u128 << cell.to_index(size);
    let mut known = vec![];
    for cell in puzzle.all_grid_cells() {
      let value = solver.state.value_at(&cell);
      if value != 0 {
        known.push((bit(cell), value));
      }
    }
    for cage in &constraint.killer_cages {
      let Some(sum) = cage.sum else { continue };
      // A cage can extend outside the houses if those cells are already filled.
      let mut empty = 0;
      let mut fixed = 0;
      for &cell in cage.region.iter() {
        let value = solver.state.value_at(&cell);
        if value == 0 {
          empty |= bit(cell);
        } else {
          fixed += value;
        }
      }
      if empty != 0 {
        let Some(remaining) = sum.checked_sub(fixed) else { return vec![] };
        known.push((empty, remaining));
      }
    }

    // Cells outside every known sum will remain uncovered even if the group grows.
    let covered = known.iter().fold(0, |mask, (cells, _)| mask | cells);
    let mut houses = vec![];
    for area in puzzle.all_house_areas() {
      let cells = puzzle.area_cells(&area);
      let mask = cells.iter().copied().map(bit).fold(0, |a, b| a | b);
      if (mask & !covered).count_ones() > MAX_REMAINDER {
        continue
      }
      let steps = self.find_steps(solver, std::slice::from_ref(&area), mask, &known);
      if !steps.is_empty() {
        return steps
      }

      // Grow only rows, columns and the main regions. Extra houses still
      // participate in the single-house rule above.
      match area {
        Area::Row(_) | Area::Column(_) => {},
        Area::Region(i) if i < size => {},
        _ => continue,
      }
      let neighbours = cells.iter()
        .flat_map(|cell| cell.otrhogonal_neighbours(size))
        .map(bit).fold(0, |a, b| a | b);
      houses.push((area, mask, neighbours));
    }

    // Try smaller groups first and use shared cell edges to identify neighbours.
    let mut groups: VecDeque<_> = houses.iter()
      .map(|(area, mask, neighbours)| (vec![area.clone()], *mask, *neighbours))
      .collect();
    let mut seen = HashSet::new();
    while let Some((areas, cells, neighbours)) = groups.pop_front() {
      let kind = discriminant(&areas[0]);
      for (area, mask, border) in &houses {
        if discriminant(area) != kind || cells & mask != 0 || neighbours & mask == 0 {
          continue
        }
        let combined = cells | mask;
        if (combined & !covered).count_ones() > MAX_REMAINDER || !seen.insert((kind, combined)) {
          continue
        }
        let mut next = areas.clone();
        next.push(area.clone());
        let steps = self.find_steps(solver, &next, combined, &known);
        if !steps.is_empty() {
          return steps
        }
        groups.push_back((next, combined, neighbours | border));
      }
    }

    vec![]
  }
}

impl Killer45 {
  fn find_steps(&self, solver: &LogicalSolver, areas: &[Area], mut cells: u128, known: &[(u128, u32)]) -> Vec<SolutionStep> {
    let size = solver.state.puzzle.grid_size as u32;
    let mut sum = areas.len() as u32 * size * (size + 1) / 2;
    for &(mask, value) in known {
      // Never subtract a crossing or overlapping cage twice.
      if cells & mask == mask {
        cells &= !mask;
        let Some(left) = sum.checked_sub(value) else { return vec![] };
        sum = left;
      }
    }

    if cells == 0 || cells.count_ones() > MAX_REMAINDER {
      return vec![]
    }

    let mut empty_cells = vec![];
    while cells != 0 {
      empty_cells.push(CellPosition::from_index(cells.trailing_zeros() as usize, solver.state.puzzle.grid_size));
      cells &= cells - 1;
    }

    solver.detect_invalid_sum_candidates(&empty_cells, sum).into_iter()
      .map(|(cell, values)| self.build_simple_solution_step(values, areas.to_vec(), vec![cell]))
      .collect()
  }
}
