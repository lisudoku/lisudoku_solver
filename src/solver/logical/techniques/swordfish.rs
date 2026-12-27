use crate::solver::logical::logical_solver::LogicalSolver;
use crate::solver::logical::techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase};
use crate::solver::types::CandidateSet;
use crate::types::{Area, CellPosition, SolutionStep};
use itertools::Itertools;

#[derive(Clone, Debug)]
pub(crate) struct Swordfish;

#[derive(Clone)]
struct Line<'a> {
  area: &'a Area,
  cells: Vec<CellPosition>,
  positions: CandidateSet,
}

impl TechniqueDefinition for Swordfish {
  fn kind(&self) -> TechniqueKind { TechniqueKind::Swordfish }

  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active {
      return vec![]
    }

    let Some(regions) = solver.state.puzzle.region() else { return vec![] };
    let rows = regions.row_areas();
    let cols = regions.col_areas();

    for (bases, covers) in [(&rows, &cols), (&cols, &rows)] {
      if let Some(step) = self.find_in_lines(solver, bases, covers) {
        return vec![step]
      }
    }
    vec![]
  }
}

impl Swordfish {
  fn find_in_lines(&self, solver: &LogicalSolver, bases: &[Area], covers: &[Area]) -> Option<SolutionStep> {
    let mut lines_by_value = vec![vec![]; solver.state.puzzle.grid_size];
    for area in bases {
      for (value, cells) in solver.state.compute_cells_by_value_in_area(area, &solver.state.candidates) {
        if !(2..=3).contains(&cells.len()) {
          continue
        }
        let positions = cells.iter().map(|cell| {
          if matches!(area, Area::Row(_)) { cell.col as u32 } else { cell.row as u32 }
        }).collect();
        lines_by_value[value as usize - 1].push(Line { area, cells, positions });
      }
    }

    for (index, lines) in lines_by_value.iter().enumerate() {
      let value = index as u32 + 1;
      for group in lines.iter().array_combinations::<3>() {
        // Three rows must place the digit in exactly three columns, or vice versa.
        let [a, b, c] = group.map(|line| line.positions);
        let positions = a.union(&b).union(&c);
        if positions.len() != 3 {
          continue
        }
        // If two base lines fit in just two covers, they already form an X-Wing.
        if a.union(&b).len() == 2 || a.union(&c).len() == 2 || b.union(&c).len() == 2 {
          continue
        }

        let cells = group.iter().flat_map(|line| &line.cells).copied().collect_vec();
        let mut areas = group.iter().map(|line| line.area.clone()).collect_vec();
        let mut affected_cells = vec![];
        for i in positions {
          let cover = &covers[i as usize];
          areas.push(cover.clone());
          affected_cells.extend(solver.state.area_cells_with_candidate(cover, value)
            .into_iter().filter(|cell| !cells.contains(cell)));
        }
        if !affected_cells.is_empty() {
          return Some(self.build_solution_step(cells, vec![value], areas, affected_cells))
        }
      }
    }
    None
  }
}
