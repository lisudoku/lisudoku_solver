use crate::solver::constraints::odd_even_count::forced_parity;
use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase};
use crate::solver::types::CandidateSet;
use crate::types::{Area, CellPosition, SolutionStep};

#[derive(Clone, Debug)]
pub(crate) struct OddEvenCountCandidateUpdate;

impl TechniqueDefinition for OddEvenCountCandidateUpdate {
  fn kind(&self) -> TechniqueKind { TechniqueKind::OddEvenCountCandidateUpdate }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateValidity }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let state = &solver.state;
    if !state.candidates_active {
      return vec![]
    }
    let Some(constraint) = state.puzzle.odd_even_count() else { return vec![] };

    for circle in &constraint.circles {
      let (centers, neighbours) = circle.supported(state.grid(), Some(&state.candidates));
      let mut steps = vec![];
      let mut eliminate = |cell: CellPosition, allowed: CandidateSet| {
        let removed = state.candidates[cell.row][cell.col].difference(&allowed);
        if !removed.is_empty() {
          steps.push(self.build_simple_solution_step(
            removed.into_iter().collect(),
            vec![Area::Cell(circle.center.row, circle.center.col)],
            vec![cell],
          ));
        }
      };
      eliminate(circle.center, centers);
      for &cell in &circle.neighbours {
        let digits = state.candidates[cell.row][cell.col];
        // Single-parity neighbours were counted as forced, not undecided.
        if !digits.is_empty() && forced_parity(digits).is_none() {
          eliminate(cell, neighbours);
        }
      }
      if !steps.is_empty() {
        return steps
      }
    }
    vec![]
  }
}
