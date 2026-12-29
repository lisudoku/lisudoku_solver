use crate::{
  solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}}, types::CandidateSet},
  types::{Area, CellPosition, SolutionStep},
};
use super::combinations::{
  cell_combination_logic::CellCombinationLogic,
  cell_combinations_runner::CellCombinationsRunner,
};

#[derive(Clone, Debug)]
pub(crate) struct KillerAdvancedCandidateUpdate;

#[derive(Clone, Debug)]
pub(crate) struct KillerCommonPeerElimination;

impl TechniqueDefinition for KillerAdvancedCandidateUpdate {
  fn kind(&self) -> TechniqueKind { TechniqueKind::KillerAdvancedCandidateUpdate }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }
  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    find_eliminations(solver, self, true)
  }
}

impl TechniqueDefinition for KillerCommonPeerElimination {
  fn kind(&self) -> TechniqueKind { TechniqueKind::KillerCommonPeerElimination }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }
  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    find_eliminations(solver, self, false)
  }
}

struct Cage<'a> {
  cells: &'a [CellPosition],
  target: u32,
}

impl CellCombinationLogic for Cage<'_> {
  fn cells(&self) -> Vec<CellPosition> { self.cells.to_vec() }
  fn should_check_all_cells_in_set(&self) -> bool { true }

  fn is_value_valid_candidate_in_cell(&self, runner: &CellCombinationsRunner, value: u32, index: usize) -> bool {
    let sum = runner.state.used_candidates[..index].iter().sum::<u32>() + value;
    let remaining = (self.cells.len() - index - 1) as u32;
    let size = runner.solver.state.puzzle.grid_size as u32;
    let min = remaining * (remaining + 1) / 2;
    let max = remaining * (2 * size + 1 - remaining) / 2;
    (sum + min..=sum + max).contains(&self.target)
  }
}

fn find_eliminations(solver: &LogicalSolver, technique: &impl TechniqueDefinition, inside: bool) -> Vec<SolutionStep> {
  let s = &solver.state;
  if !s.candidates_active { return vec![] }
  let Some(killer) = s.puzzle.killer() else { return vec![] };
  for (i, cage) in killer.killer_cages.iter().enumerate() {
    let Some(sum) = cage.sum else { continue };
    let cells = s.filter_empty_cells(&cage.region);
    // Propagate large cages using the regular sum rule until at most five
    // cells remain. Interactions need positional assignments, not just sets.
    if !(2..=5).contains(&cells.len()) || cells.len() > s.puzzle.grid_size { continue }
    let fixed: u32 = cage.region.iter().map(|c| s.value_at(c)).sum();
    let Some(target) = sum.checked_sub(fixed) else { continue };
    let mut runner = CellCombinationsRunner::new(solver, Box::new(Cage { cells: &cells, target }));
    let (_, combinations) = runner.run();
    if combinations.is_empty() { continue }

    let mut peers = Vec::new();
    for p in s.all_empty_cells() {
      if cells.contains(&p) { continue }
      let visible: Vec<_> = cells.iter().enumerate().filter_map(|(j, c)|
        s.puzzle.cells_are_peers(&p, c).then_some(j)
      ).collect();
      if visible.is_empty() { continue }
      let candidates = s.candidates[p.row][p.col];
      if inside && visible.len() < candidates.len() { continue }
      peers.push((p, candidates, visible));
    }

    let blocked = |digits: &[u32], indices: &[usize]| -> CandidateSet {
      indices.iter().map(|&j| digits[j]).collect()
    };
    let invalid = if inside {
      // A combination that leaves an outside cell with no candidate is impossible.
      let mut supported = vec![CandidateSet::new(); cells.len()];
      for digits in &combinations {
        if peers.iter().any(|(_, options, seen)| options.is_subset(&blocked(digits, seen))) {
          continue
        }
        for (set, &digit) in supported.iter_mut().zip(digits) { set.insert(digit); }
      }
      solver.cell_candidates_diff(&cells, &supported)
    } else {
      // Only remove a digit from a peer if every possible placement blocks it.
      peers.into_iter().filter_map(|(cell, mut eliminate, visible)| {
        for digits in &combinations {
          eliminate = eliminate.intersection(&blocked(digits, &visible));
          if eliminate.is_empty() { return None }
        }
        Some((cell, eliminate.into_iter().collect()))
      }).collect()
    };
    if !invalid.is_empty() {
      return invalid.into_iter().map(|(cell, values)| {
        technique.build_simple_solution_step(values, vec![Area::KillerCage(i)], vec![cell])
      }).collect()
    }
  }
  vec![]
}
