use crate::{
  solver::logical::{LogicalSolver, techniques::{TechniqueDefinition, TechniqueKind, TechniquePhase}},
  types::{Area, SolutionStep},
};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub(crate) struct EqualCells;

impl TechniqueDefinition for EqualCells {
  fn kind(&self) -> TechniqueKind { TechniqueKind::EqualCells }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let s = &solver.state;
    if !s.candidates_active { return vec![] }
    let Some(arrows) = s.puzzle.arrow() else { return vec![] };

    for (index, arrow) in arrows.arrows.iter().enumerate() {
      let [circle] = arrow.circle_cells.as_slice() else { continue };
      if arrow.arrow_cells.len() < 2 || s.value_at(circle) != 0 { continue }
      let candidates = s.candidates[circle.row][circle.col];
      if candidates.is_empty() { continue }

      // A one-digit sum of two or more positive terms differs from every
      // term. A one-cell arrow, on the other hand, copies its circle.
      let mut different: HashSet<_> = s.puzzle.all_cell_peers_unconstrained(circle).into_iter().collect();
      different.extend(arrow.arrow_cells.iter().copied());
      let mut reasons = vec![Area::Arrow(index)];
      loop {
        let before = different.len();
        for (i, other) in arrows.arrows.iter().enumerate() {
          let ([a], [b]) = (other.circle_cells.as_slice(), other.arrow_cells.as_slice()) else { continue };
          if (different.contains(a) && different.insert(*b)) || (different.contains(b) && different.insert(*a)) {
            reasons.push(Area::Arrow(i));
          }
        }
        if different.len() == before { break }
      }

      // Every full house contains the circle's value. If exactly one place
      // can match it, the two cells must take the same value.
      for house in s.puzzle.all_house_areas() {
        let cells = s.puzzle.area_cells(&house);
        if cells.contains(circle) { continue }
        let mut possible = cells.iter().filter(|cell| {
          if different.contains(*cell) { return false }
          match s.value_at(cell) {
            0 => !candidates.is_disjoint(&s.candidates[cell.row][cell.col]),
            value => candidates.contains(&value),
          }
        });
        let Some(&target) = possible.next() else { continue };
        if possible.next().is_some() || s.value_at(&target) != 0 { continue }

        let other = s.candidates[target.row][target.col];
        if candidates == other { continue }
        reasons.push(house);
        return [(*circle, candidates.difference(&other)), (target, other.difference(&candidates))]
          .into_iter().filter(|(_, remove)| !remove.is_empty()).map(|(cell, remove)|
            self.build_solution_step(vec![*circle, target], remove.into_iter().collect(),
              reasons.clone(), vec![cell])
          ).collect()
      }
    }
    vec![]
  }
}
