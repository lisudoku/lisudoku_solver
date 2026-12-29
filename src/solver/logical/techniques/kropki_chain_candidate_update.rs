use crate::solver::constraints::{CandidateMode, ConstraintDefinition, PeerMode};
use crate::solver::constraints::kropki::KropkiConstraint;
use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniquePhase};
use crate::solver::logical::techniques::combinations::cell_combination_logic::CellsCacheKey;
use crate::solver::logical::techniques::combinations::cell_combinations_runner::CellCombinationsRunnerResult;
use crate::solver::logical::techniques::TechniqueKind;
use crate::solver::types::CandidateSet;
use crate::types::{SolutionStep, CellPosition, KropkiDot, Area, KropkiDotType};
use super::combinations::cell_combination_logic::CellCombinationLogic;
use super::combinations::cell_combinations_runner::CellCombinationsRunner;
use itertools::Itertools;
use std::collections::{HashSet, VecDeque, HashMap};

// X can't be a candidate in this cell because it violates the dot chain

#[derive(Clone, Debug)]
pub(crate) struct KropkiChainCandidateUpdate {
  chain_limit: bool,
}

impl TechniqueDefinition for KropkiChainCandidateUpdate {
  fn kind(&self) -> TechniqueKind { if self.chain_limit { TechniqueKind::KropkiPairCandidateUpdate } else { TechniqueKind::KropkiChainCandidateUpdate } }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateValidity }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let mut steps = self.find_kropki_candidate_updates(solver);

    if self.chain_limit {
      for step in steps.iter_mut() {
        step.technique_kind = TechniqueKind::KropkiPairCandidateUpdate;
        step.areas.remove(0);
      }
    }

    steps
  }
}

impl KropkiChainCandidateUpdate {
  pub(crate) fn new(chain_limit: bool) -> KropkiChainCandidateUpdate {
    KropkiChainCandidateUpdate { chain_limit }
  }

  pub(crate) fn find_kropki_candidate_updates(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active {
      return vec![]
    }

    let Some(constraint) = solver.state.puzzle.kropki() else { return vec![] };
    if constraint.kropki_dots.is_empty() {
      return vec![]
    }

    let mut steps_by_cell: HashMap<CellPosition, SolutionStep> = HashMap::new();

    for area in solver.state.puzzle.all_region_areas() {
      let mut dot_types = vec![ KropkiDotType::Consecutive, KropkiDotType::Double ];
      if self.chain_limit {
        // Kropki pairs handle negative dots, the rest handled by chains
        dot_types = vec![ KropkiDotType::Negative ];
      }
      for dot_type in dot_types {
        let area_steps = self.find_kropki_area_candidate_updates(
          solver,
          &area,
          dot_type,
        );

        for step in area_steps {
          let cell = step.affected_cells[0];
          if steps_by_cell.contains_key(&cell) {
            steps_by_cell
              .entry(cell)
              .and_modify(|entry| {
                if step.values.len() > entry.values.len() {
                  *entry = step;
                }
              });
          } else {
            steps_by_cell.insert(cell, step);
          }
        }
      }
    }

    let steps: Vec<SolutionStep> = steps_by_cell
      .into_values()
      .sorted_by_key(|step| step.affected_cells[0])
      .collect();

    steps
  }

  fn find_kropki_area_candidate_updates(&self, solver: &LogicalSolver, area: &Area, dot_type: KropkiDotType) -> Vec<SolutionStep> {
    let kropki_ccs = Self::compute_area_kropki_ccs(solver, area, dot_type, self.chain_limit);

    kropki_ccs.into_iter().flat_map(|(cells, indices)| {
      let invalid_candidates = self.find_kropki_ccs_invalid_candidate(solver, &cells);

      let current_steps: Vec<SolutionStep> = invalid_candidates.into_iter().map(|(cell, invalid_values)| {
        let mut areas = vec![ area.clone() ];
        areas.extend(indices.iter().map(|&idx| Area::KropkiDot(idx)).collect::<Vec<Area>>());

        self.build_simple_solution_step(
          invalid_values,
          areas,
          vec![ cell ],
        )
      }).collect();

      current_steps
    }).collect()
  }

  pub(crate) fn compute_area_kropki_ccs(solver: &LogicalSolver, area: &Area, dot_type: KropkiDotType, chain_limit: bool) -> Vec<(Vec<CellPosition>,Vec<usize>)> {
    if let Some(cached_result) = solver.caches.area_kropki_ccs_cache.borrow().get(&(area.clone(), dot_type, chain_limit)).cloned() {
      return cached_result
    }

    let constraint = KropkiComponents { solver };
    let result = constraint.run_area(area, dot_type, chain_limit);

    solver.caches.area_kropki_ccs_cache.borrow_mut().insert((area.clone(), dot_type, chain_limit), result.clone());

    result
  }

  fn find_kropki_ccs_invalid_candidate(&self, solver: &LogicalSolver, cells: &[CellPosition]) -> Vec<(CellPosition, Vec<u32>)> {
    let (valid_candidates, _) = Self::mark_kropki_valid_candidates(solver, cells);
    let invalid_candidates = solver.cell_candidates_diff(cells, &valid_candidates);

    invalid_candidates
  }

  pub(crate) fn find_kropki_ccs_combinations(solver: &LogicalSolver, cells: &[CellPosition]) -> Vec<Vec<u32>> {
    let (_, combinations_list) = Self::mark_kropki_valid_candidates(solver, cells);

    combinations_list
  }

  pub(crate) fn mark_kropki_valid_candidates(solver: &LogicalSolver, cells: &[CellPosition]) -> (Vec<CandidateSet>, Vec<Vec<u32>>) {
    let mut kropki_chain_combinatons_logic_factory = solver.caches.kropki_chain_combinatons_logic_factory.borrow_mut();
    let combination_logic = kropki_chain_combinatons_logic_factory.create(cells, solver);
    let mut combinations_runner = CellCombinationsRunner::new(
      solver,
      Box::new(combination_logic),
    );

    combinations_runner.run()
  }
}

struct KropkiComponents<'a> {
  solver: &'a LogicalSolver,
}

impl<'a> KropkiComponents<'a> {
  fn run_area(&self, area: &Area, dot_type: KropkiDotType, chain_limit: bool) -> Vec<(Vec<CellPosition>, Vec<usize>)> {
    let area_cells = self.solver.state.puzzle.area_cells(area);

    let Some(constraint) = self.solver.state.puzzle.kropki() else { return vec![] };

    // Separate case when we are only interested in pairs
    if chain_limit {
      return self.compute_area_kropki_pairs_ccs(&area_cells, dot_type, constraint);
    }

    let mut ccs = vec![];
    // TODO: use CellPositionSet or CandidateSet
    let area_cells_set: HashSet<CellPosition> = area_cells.iter().copied().collect();
    let mut covered_cells = vec![ vec![ false; self.solver.state.puzzle.grid_size ]; self.solver.state.puzzle.grid_size ];
    for cell in &area_cells {
      if covered_cells[cell.row][cell.col] {
        continue
      }

      covered_cells[cell.row][cell.col] = true;

      let mut queue: VecDeque<CellPosition> = VecDeque::new();
      queue.push_back(*cell);
      let mut cc_cells = vec![ *cell ];
      let mut cc_indices: Vec<usize> = vec![];

      while !queue.is_empty() {
        let cell = queue.pop_front().unwrap();

        let dots = self.cell_kropki_dots(&cell, dot_type, constraint);

        for (dot_index, dot) in dots {
          let other_cell = dot.other_cell(&cell);
          if !area_cells_set.contains(&other_cell) {
            continue
          }
          if covered_cells[other_cell.row][other_cell.col] {
            continue
          }

          covered_cells[other_cell.row][other_cell.col] = true;
          queue.push_back(other_cell);
          cc_cells.push(other_cell);
          cc_indices.push(dot_index);
        }
      }

      if cc_cells.len() > 1 {
        ccs.push((cc_cells, cc_indices));
      }
    }

    ccs
  }

  fn cell_kropki_dots(&self, cell: &CellPosition, dot_type: KropkiDotType, constraint: &'a KropkiConstraint) -> Vec<(usize, &'a KropkiDot)> {
    let kropki_areas = constraint.cell_region_areas(&cell, PeerMode::Full, CandidateMode::Full);

    kropki_areas.into_iter().filter_map(|kroki_dot_area| {
      let Area::KropkiDot(kropki_dot_index) = kroki_dot_area else { panic!() };

      let kropki_dot = &constraint.kropki_dots[kropki_dot_index];
      if kropki_dot.dot_type == dot_type {
        Some((kropki_dot_index, kropki_dot))
      } else {
        None
      }
    }).collect::<Vec<(usize, &KropkiDot)>>()
  }

  fn compute_area_kropki_pairs_ccs(&self, area_cells: &[CellPosition], dot_type: KropkiDotType, constraint: &'a KropkiConstraint) -> Vec<(Vec<CellPosition>,Vec<usize>)> {
    area_cells.iter().flat_map(|cell| {
      let dots = self.cell_kropki_dots(&cell, dot_type, constraint);

      dots.into_iter().map(|(dot_index, dot)| {
        let cc_cells = vec![ dot.cell_1, dot.cell_2 ];
        let cc_indices = vec![ dot_index ];
        (cc_cells, cc_indices)
      }).collect::<Vec<(Vec<CellPosition>,Vec<usize>)>>()
    }).collect()
  }
}

pub(crate) struct KropkiChainCombinationsLogic<'a> {
  cells: &'a [CellPosition],
  cache: &'a mut KropkiChainCombinationLogicCache,
  solver: &'a LogicalSolver,
}

impl KropkiChainCombinationsLogic<'_> {
  fn new<'a>(cells: &'a [CellPosition], cache: &'a mut KropkiChainCombinationLogicCache, solver: &'a LogicalSolver) -> KropkiChainCombinationsLogic<'a> {
    KropkiChainCombinationsLogic {
      cells,
      cache,
      solver,
    }
  }

  fn cache_key(&self) -> KropkiCacheKey {
    // is_value_valid_candidate_in_cell also reads filled neighbours outside
    // the chain. The brute solver reuses this cache across different guesses.
    let state = &self.solver.state;
    let mut neighbours = Vec::new();
    if let Some(constraint) = state.puzzle.kropki() {
      for cell in self.cells {
        for dot in constraint.dots_at(cell) {
          let other = dot.other_cell(cell);
          let value = state.value_at(&other);
          if value != 0 && !self.cells.contains(&other) { neighbours.push((other, value)); }
        }
      }
    }
    (state.cells_to_cache_key(self.cells), neighbours)
  }
}

impl CellCombinationLogic for KropkiChainCombinationsLogic<'_> {
  fn cells(&self) -> Vec<CellPosition> {
      self.cells.to_vec()
  }

  fn is_value_valid_candidate_in_cell(&self, runner: &CellCombinationsRunner, value: u32, index: usize) -> bool {
    let cell = &runner.cells[index];

    let Some(constraint) = runner.solver.state.puzzle.kropki() else { return false };

    for kropki_dot in constraint.dots_at(cell) {
      let other_cell = kropki_dot.other_cell(cell);

      let other_value = runner.state.temp_grid[other_cell.row][other_cell.col];
      if !kropki_dot.check_values(value, other_value) {
        return false
      }
    }
    true
  }

  fn should_check_all_cells_in_set(&self) -> bool { true }

  fn cached_result(&self) -> Option<&CellCombinationsRunnerResult> {
    self.cache.get(&self.cache_key())
  }

  fn cache_result(&mut self, result: &CellCombinationsRunnerResult) {
    self.cache.insert(self.cache_key(), result.to_owned());
  }
}

type KropkiCacheKey = (CellsCacheKey, Vec<(CellPosition, u32)>);
type KropkiChainCombinationLogicCache = HashMap<KropkiCacheKey, CellCombinationsRunnerResult>;

// TODO: think about whether this factory approach is worth it or just put the cache in the solver
pub(crate) struct KropkiChainCombinationLogicFactory {
  cache: KropkiChainCombinationLogicCache,
}

impl<'a> KropkiChainCombinationLogicFactory {
  pub(crate) fn new() -> KropkiChainCombinationLogicFactory {
    KropkiChainCombinationLogicFactory {
      cache: HashMap::new(),
    }
  }

  pub(crate) fn create(&'a mut self, cells: &'a [CellPosition], solver: &'a LogicalSolver) -> KropkiChainCombinationsLogic<'a> {
    KropkiChainCombinationsLogic::new(cells, &mut self.cache, solver)
  }
}
