use itertools::MinMaxResult::MinMax;
use itertools::{Itertools};
use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase};
use crate::solver::types::CandidateSet;
use crate::types::{CellPosition, SolutionStep};

// A cell with only candidates X and X+1 can't be adjacent to cells with either candidate value.

#[derive(Clone, Debug)]
pub(crate) struct NonConsecutiveCandidateUpdate;

impl TechniqueDefinition for NonConsecutiveCandidateUpdate {
  fn kind(&self) -> TechniqueKind { TechniqueKind::NonConsecutiveCandidateUpdate }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active || solver.state.puzzle.non_consecutive().is_none() {
      return vec![]
    }

    for cell in solver.state.all_empty_cells() {
      let cell_candidates = solver.state.candidates[cell.row][cell.col];
      if !(2..=3usize).contains(&cell_candidates.len()) {
        continue
      }

      if let MinMax(min, max) = cell_candidates.into_iter().minmax() {
        if max - min > 2 {
          continue
        }

        if max - min == 2 {
          let affected_cells = Self::cell_orthogonal_neighbours_with_any_candidates(
            &cell,
            &CandidateSet::from([ min + 1 ]),
            &solver,
          );
          if affected_cells.is_empty() {
            continue
          }
          return vec![
            self.build_solution_step(
              vec![ cell ],
              vec![ min + 1 ],
              vec![],
              affected_cells,
            )
          ]
        }

        if max - min == 1 {
          let affected_cells = Self::cell_orthogonal_neighbours_with_any_candidates(
            &cell,
            &CandidateSet::from([ min, min + 1 ]),
            &solver,
          );
          if affected_cells.is_empty() {
            continue
          }
          return vec![
            self.build_solution_step(
              vec![ cell ],
              vec![ min, min + 1 ],
              vec![],
              affected_cells,
            )
          ]
        }
      }

    }

    vec![]
  }
}

impl NonConsecutiveCandidateUpdate {
  /// Returns cells orthogonally adjacent to <cell> which have any of <values> candidates
  fn cell_orthogonal_neighbours_with_any_candidates(cell: &CellPosition, values: &CandidateSet, solver: &LogicalSolver) -> Vec<CellPosition> {
    let adjcent_cells = cell.otrhogonal_neighbours(solver.state.puzzle.grid_size);
    solver.state.filter_cells_with_any_candidates(&adjcent_cells, values)
  }
}
