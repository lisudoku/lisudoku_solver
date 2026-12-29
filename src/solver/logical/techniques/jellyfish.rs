use crate::{
  solver::logical::{LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}},
  types::{Area, CellPosition, SolutionStep},
};
use itertools::Itertools;

#[derive(Clone, Debug)]
pub(crate) struct Jellyfish;

impl TechniqueDefinition for Jellyfish {
  fn kind(&self) -> TechniqueKind { TechniqueKind::Jellyfish }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active { return vec![] }
    let Some(region) = solver.state.puzzle.region() else { return vec![] };
    let rows = region.row_areas();
    let columns = region.col_areas();
    for (bases, covers) in [(&rows, &columns), (&columns, &rows)] {
      for digit in 1..=solver.state.puzzle.grid_size as u32 {
        let lines: Vec<_> = bases.iter().filter_map(|area| {
          let cells = solver.state.area_cells_with_candidate(area, digit);
          if !(2..=4).contains(&cells.len()) { return None }
          let mask = cells.iter().fold(0u32, |bits, cell| {
            let index = if matches!(area, Area::Row(_)) { cell.col } else { cell.row };
            bits | (1 << index)
          });
          Some((area, cells, mask))
        }).collect();

        for group in lines.iter().combinations(4) {
          let mask = group.iter().fold(0u32, |bits, line| bits | line.2);
          if mask.count_ones() != 4 { continue }

          // Do not report a smaller fish padded with unrelated lines.
          if (2..=3).any(|n| group.iter().combinations(n).any(|subset|
            subset.iter().fold(0u32, |bits, line| bits | line.2).count_ones() <= n as u32
          )) { continue }

          let cells: Vec<CellPosition> = group.iter().flat_map(|line| line.1.iter().copied()).collect();
          let mut areas: Vec<Area> = group.iter().map(|line| line.0.clone()).collect();
          let mut affected = vec![];
          for (i, cover) in covers.iter().enumerate() {
            if mask & (1 << i) == 0 { continue }
            areas.push(cover.clone());
            affected.extend(solver.state.area_cells_with_candidate(cover, digit)
              .into_iter().filter(|cell| !cells.contains(cell)));
          }
          if !affected.is_empty() {
            return vec![self.build_solution_step(cells, vec![digit], areas, affected)]
          }
        }
      }
    }
    vec![]
  }
}
