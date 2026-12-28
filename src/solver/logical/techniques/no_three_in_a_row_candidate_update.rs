use crate::solver::constraints::no_three_in_a_row::NoThreeInARowConstraint;
use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase};
use crate::types::{Area, SolutionStep};

#[derive(Clone, Debug)]
pub(crate) struct NoThreeInARowCandidateUpdate;

impl TechniqueDefinition for NoThreeInARowCandidateUpdate {
  fn kind(&self) -> TechniqueKind { TechniqueKind::NoThreeInARowCandidateUpdate }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateValidity }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let state = &solver.state;
    if !state.candidates_active {
      return vec![]
    }
    let Some(constraint) = state.puzzle.no_three_in_a_row() else { return vec![] };

    for &cells in &constraint.triples {
      let parities = cells.map(|cell|
        NoThreeInARowConstraint::parity(cell, state.grid(), &state.candidates)
      );
      let (target, excluded) = match parities {
        [None, Some(a), Some(b)] if a == b => (cells[0], a),
        [Some(a), None, Some(b)] if a == b => (cells[1], a),
        [Some(a), Some(b), None] if a == b => (cells[2], a),
        _ => continue,
      };

      let values: Vec<u32> = state.candidates[target.row][target.col].into_iter()
        .filter(|v| v % 2 == excluded)
        .collect();

      // Re-evaluate overlapping triples after each elimination.
      if !values.is_empty() {
        return vec![self.build_simple_solution_step(values, vec![Area::Adhoc(cells.to_vec())], vec![target])]
      }
    }

    vec![]
  }
}
