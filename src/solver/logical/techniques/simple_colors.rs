use crate::{
  solver::logical::{LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}},
  types::{Area, CellPosition, SolutionStep},
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug)]
pub(crate) struct SimpleColors;

impl TechniqueDefinition for SimpleColors {
  fn kind(&self) -> TechniqueKind { TechniqueKind::SimpleColors }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    if !solver.state.candidates_active { return vec![] }

    let links = solver.all_strong_links_by_value();
    let sees = |a: &CellPosition, b: &CellPosition| solver.state.puzzle.cells_are_peers(a, b);
    for digit in 1..=solver.state.puzzle.grid_size as u32 {
      let Some(edges) = links.get(&digit) else { continue };
      let mut neighbours: BTreeMap<_, Vec<_>> = BTreeMap::new();
      for (_, _, a, b) in edges {
        neighbours.entry(*a).or_default().push(*b);
        neighbours.entry(*b).or_default().push(*a);
      }

      let mut seen = BTreeSet::new();
      for &start in neighbours.keys() {
        if seen.contains(&start) { continue }
        // Colors have meaning only inside a single connected component.
        let mut colors = BTreeMap::from([(start, false)]);
        let mut queue = VecDeque::from([start]);
        let mut consistent = true;
        while let Some(cell) = queue.pop_front() {
          seen.insert(cell);
          let next = !colors[&cell];
          for &other in &neighbours[&cell] {
            if let Some(&color) = colors.get(&other) {
              consistent &= color == next;
            } else {
              colors.insert(other, next);
              queue.push_back(other);
            }
          }
        }
        if !consistent || colors.len() < 3 { continue }

        let (a, b): (Vec<_>, Vec<_>) = colors.keys().copied().partition(|c| colors[c]);
        // Wrap: one color contradicts itself. Trap: an uncolored candidate
        // sees both colors and must be false whichever color is true.
        let conflict = |side: &[CellPosition]| side.iter().enumerate().any(|(i, x)|
          side[..i].iter().any(|y| sees(x, y))
        );
        let affected = match (conflict(&a), conflict(&b)) {
          (true, false) => a.clone(),
          (false, true) => b.clone(),
          (true, true) => continue,
          (false, false) => solver.state.all_empty_cells().filter(|c|
            !colors.contains_key(c) && solver.state.candidates[c.row][c.col].contains(&digit) &&
            a.iter().any(|x| sees(c, x)) && b.iter().any(|x| sees(c, x))
          ).collect(),
        };
        if !affected.is_empty() {
          let areas = edges.iter().filter(|(_, _, x, _)| colors.contains_key(x))
            .map(|(area, _, _, _)| area.clone()).collect::<Vec<Area>>();
          return vec![self.build_solution_step(
            colors.into_keys().collect(), vec![digit], areas, affected,
          )]
        }
      }
    }
    vec![]
  }
}
