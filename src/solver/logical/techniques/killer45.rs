use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}}, types::{Area, CellPosition, SolutionStep}};
use itertools::Itertools;
use std::collections::HashSet;

// Area A's cells must be 45 and after subtracting killer cages there is Y left.
// After trying value combinations that sum up to Y eliminate values that do no appear
// in any valid sum.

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

    // Prefer the original one-to-three-cell deductions before using the
    // sum DP to handle larger remainders without enumerating permutations.
    let mut fallback = vec![];
    for area in solver.state.puzzle.all_house_areas() {
      let Some((cells, sum)) = Self::remainder(solver, &area) else { continue };
      if cells.is_empty() || (cells.len() > 3 && !fallback.is_empty()) { continue }

      let invalid = solver.detect_invalid_sum_candidates(&cells, sum);
      if invalid.is_empty() { continue }
      let steps = invalid.into_iter().map(|(cell, values)| {
        self.build_simple_solution_step(values, vec![area.clone()], vec![cell])
      }).collect();
      if cells.len() <= 3 { return steps }
      fallback = steps;
    }
    fallback
  }
}

impl Killer45 {
  fn remainder(solver: &LogicalSolver, area: &Area) -> Option<(Vec<CellPosition>, u32)> {
    let state = &solver.state;
    let size = state.puzzle.grid_size as u32;
    let fixed: u32 = state.puzzle.area_cells(area).iter().map(|c| state.value_at(c)).sum();
    let mut rest = (size * (size + 1) / 2).checked_sub(fixed)?;
    let mut left: HashSet<_> = state.area_empty_cells(area).into_iter().collect();
    let initial_len = left.len();
    for cage in &state.puzzle.killer()?.killer_cages {
      let Some(total) = cage.sum else { continue };
      let empty = state.filter_empty_cells(&cage.region);
      // Only subtract unfilled cells that are still in this house. This also
      // prevents double counting when two cages overlap.
      if empty.is_empty() || !empty.iter().all(|c| left.contains(c)) { continue }
      let placed = cage.region.iter().map(|c| state.value_at(c)).sum();
      rest = rest.checked_sub(total.checked_sub(placed)?)?;
      for cell in empty { left.remove(&cell); }
    }
    if left.len() == initial_len { return None }
    Some((left.into_iter().sorted().collect(), rest))
  }
}
