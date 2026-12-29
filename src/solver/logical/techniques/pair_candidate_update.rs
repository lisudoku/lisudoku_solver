use crate::{
  solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}}, types::CandidateSet},
  types::{Area, SolutionStep},
};

#[derive(Clone, Debug)]
pub(crate) struct PairCandidateUpdate;

impl TechniqueDefinition for PairCandidateUpdate {
  fn kind(&self) -> TechniqueKind { TechniqueKind::PairCandidateUpdate }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateValidity }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let state = &solver.state;
    if !state.candidates_active { return vec![] }
    let Some(pairs) = state.puzzle.pairs() else { return vec![] };
    for &(a, b, rule) in &pairs.edges {
      for (cell, other) in [(a, b), (b, a)] {
        if state.value_at(&cell) != 0 { continue }
        let options = match state.value_at(&other) {
          0 => state.candidates[other.row][other.col],
          value => CandidateSet::from([value]),
        };
        let invalid: Vec<_> = state.candidates[cell.row][cell.col].into_iter()
          .filter(|&x| !options.into_iter().any(|y| rule.accepts(x, y))).collect();
        if !invalid.is_empty() {
          return vec![self.build_simple_solution_step(invalid, vec![Area::Adhoc(vec![a, b])], vec![cell])]
        }
      }
    }
    vec![]
  }
}
