use crate::{
  solver::{logical::{LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}}, types::CandidateSet},
  types::SolutionStep,
};

#[derive(Clone, Debug)]
pub(crate) struct WWing;

impl TechniqueDefinition for WWing {
  fn kind(&self) -> TechniqueKind { TechniqueKind::WWing }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active { return vec![] }

    let wings: Vec<_> = solver.state.all_empty_cells().filter(|cell|
      solver.state.candidates[cell.row][cell.col].len() == 2
    ).collect();
    if wings.len() < 2 { return vec![] }

    let puzzle = &solver.state.puzzle;
    for (area, digit, left, right) in solver.all_strong_links() {
      // At least one wing sees a placed occurrence of digit. It must then
      // contain the other digit of the pair, so remove that from shared peers.
      for &a in &wings {
        let pair = solver.state.candidates[a.row][a.col];
        if a == right || !pair.contains(&digit) || !puzzle.cells_are_peers(&a, &left) {
          continue
        }
        for &b in &wings {
          if b == a || b == left || puzzle.cells_are_peers(&a, &b) ||
             solver.state.candidates[b.row][b.col] != pair || !puzzle.cells_are_peers(&b, &right) {
            continue
          }
          let remove = pair.difference(&CandidateSet::from([digit]));
          let affected = solver.cells_peers_with_any_candidates(&[a, b], &remove);
          if !affected.is_empty() {
            return vec![self.build_solution_step(
              vec![a, left, right, b], remove.into_iter().collect(), vec![area], affected,
            )]
          }
        }
      }
    }
    vec![]
  }
}
