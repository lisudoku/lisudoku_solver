use crate::solver::{GridCheckResult, SolveState};
use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{StepApplication, TechniqueDefinition, TechniqueKind, TechniquePhase};
use crate::types::SolutionStep;
use itertools::Itertools;

#[derive(Clone, Debug)]
pub(crate) struct XYZWing;

impl TechniqueDefinition for XYZWing {
  fn kind(&self) -> TechniqueKind { TechniqueKind::XYZWing }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn step_application(&self) -> StepApplication { StepApplication::Custom }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let state = &solver.state;
    if !state.candidates_active {
      return vec![]
    }

    for pivot in state.all_empty_cells() {
      let xyz = state.candidates[pivot.row][pivot.col];
      if xyz.len() != 3 {
        continue
      }

      let peers = state.puzzle.all_cell_peers_unconstrained(&pivot);
      let wings = peers.iter().filter_map(|&cell| {
        let pair = state.candidates[cell.row][cell.col];
        (pair.len() == 2 && pair.is_subset(&xyz)).then_some((cell, pair))
      });

      for [(first, xz), (second, yz)] in wings.array_combinations() {
        // Two distinct pairs drawn from XYZ share exactly one digit, Z.
        if xz == yz || state.puzzle.cells_are_peers(&first, &second) {
          continue
        }
        let shared = xz.intersection(&yz);
        // The pivot may itself be Z, so the target must see all three cells.
        let cells = [pivot, first, second];
        let affected = solver.cells_peers_with_any_candidates(&cells, &shared);
        if affected.is_empty() {
          continue
        }

        // Match XYWing's order: pivot, XZ, YZ with X < Y and Z removed.
        let (x, y) = xyz.difference(&shared).into_iter().collect_tuple().unwrap();
        let z = shared.into_iter().next().unwrap();
        let (xz_cell, yz_cell) = if xz.contains(&x) { (first, second) } else { (second, first) };
        return vec![self.build_solution_step(
          vec![pivot, xz_cell, yz_cell], vec![x, y, z], vec![], affected
        )]
      }
    }

    vec![]
  }

  fn apply(&self, step: &SolutionStep, state: &mut SolveState, _step_count_limit: Option<usize>) -> GridCheckResult {
    state.update_candidates(&step.affected_cells, step.values[2]);
    GridCheckResult::solved()
  }
}
