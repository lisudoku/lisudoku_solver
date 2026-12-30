use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}}, types::{Area, SolutionStep}};

#[derive(Clone, Debug)]
pub(crate) struct RossiniCandidateUpdate;

impl TechniqueDefinition for RossiniCandidateUpdate {
  fn kind(&self) -> TechniqueKind { TechniqueKind::RossiniCandidateUpdate }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateValidity }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let state = &solver.state;
    if !state.candidates_active {
      return vec![]
    }
    let Some(constraint) = state.puzzle.rossini() else { return vec![] };

    let mut steps = vec![];
    for (index, edge) in constraint.edges.iter().enumerate() {
      let domains = edge.domains(state.grid(), &state.candidates);
      let supported = edge.supported_candidates(domains);
      for (position, cell) in edge.cells.into_iter().enumerate() {
        if state.value_at(&cell) != 0 {
          continue
        }
        let removed: Vec<_> = domains[position].difference(&supported[position]).into_iter().collect();
        if !removed.is_empty() {
          steps.push(self.build_simple_solution_step(removed, vec![Area::Rossini(index)], vec![cell]));
        }
      }
    }
    steps
  }
}
