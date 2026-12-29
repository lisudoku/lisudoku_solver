use crate::{
  solver::{logical::{LogicalSolver, techniques::{
    TechniqueDefinition, TechniqueKind, TechniquePhase,
    kropki_chain_candidate_update::KropkiChainCandidateUpdate,
  }}, types::CandidateSet},
  types::{Area, CellPosition, KropkiDot, KropkiDotType, SolutionStep},
};

#[derive(Clone, Debug)]
pub(crate) struct KropkiHouse;

struct House {
  area: Area,
  cells: Vec<CellPosition>,
  permutations: Vec<Vec<u32>>,
}

// Constraints between two houses. Shared cells must agree. Distinct cells
// may see each other or be joined by a dot even across house boundaries.
#[derive(Default)]
struct Links<'a> {
  shared: Vec<(usize, usize)>,
  peers: Vec<(usize, usize)>,
  dots: Vec<(usize, usize, &'a KropkiDot)>,
}

impl Links<'_> {
  fn compatible(&self, a: &[u32], b: &[u32]) -> bool {
    self.shared.iter().all(|&(i, j)| a[i] == b[j]) &&
      self.dots.iter().all(|&(i, j, dot)| dot.check_values(a[i], b[j])) &&
      self.peers.iter().all(|&(i, j)| a[i] != b[j])
  }
}

impl TechniqueDefinition for KropkiHouse {
  fn kind(&self) -> TechniqueKind { TechniqueKind::KropkiHouse }
  fn phase(&self) -> TechniquePhase { TechniquePhase::CandidateElimination }

  fn run(&self, solver: &LogicalSolver) -> Vec<SolutionStep> {
    let state = &solver.state;
    // House domains grow factorially. Keep this last resort to small grids
    // (at most 6! permutations per house) with positive Kropki clues.
    if !state.candidates_active || state.puzzle.grid_size > 6 { return vec![] }
    let Some(kropki) = state.puzzle.kropki() else { return vec![] };
    if !kropki.kropki_dots.iter().any(|d| matches!(d.dot_type, KropkiDotType::Double | KropkiDotType::Consecutive)) {
      return vec![]
    }

    let mut houses: Vec<_> = state.puzzle.all_house_areas().map(|area| {
      let cells = state.puzzle.area_cells(&area);
      let permutations = KropkiChainCandidateUpdate::find_kropki_ccs_combinations(solver, &cells);
      House { area, cells, permutations }
    }).collect();
    let mut pairs = Vec::new();
    for (i, a) in houses.iter().enumerate() {
      for (j, b) in houses.iter().enumerate().skip(i + 1) {
        let mut links = Links::default();
        for (k, x) in a.cells.iter().enumerate() {
          for (l, y) in b.cells.iter().enumerate() {
            if x == y {
              links.shared.push((k, l));
            } else if state.puzzle.cells_are_peers(x, y) {
              links.peers.push((k, l));
            }
          }
        }
        for dot in &kropki.kropki_dots {
          for (x, y) in [(dot.cell_1, dot.cell_2), (dot.cell_2, dot.cell_1)] {
            if let (Some(k), Some(l)) = (a.cells.iter().position(|c| *c == x), b.cells.iter().position(|c| *c == y)) {
              links.dots.push((k, l, dot));
            }
          }
        }
        if !links.shared.is_empty() || !links.peers.is_empty() || !links.dots.is_empty() {
          pairs.push((i, j, links));
        }
      }
    }

    // Enforce arc consistency. Each permutation in a solution must have a
    // compatible partner in every other house, including after pruning.
    loop {
      let mut changed = false;
      for (i, j, links) in &pairs {
        let (left, right) = houses.split_at_mut(*j);
        let a = &mut left[*i].permutations;
        let b = &mut right[0].permutations;
        let before = a.len() + b.len();
        a.retain(|x| b.iter().any(|y| links.compatible(x, y)));
        b.retain(|y| a.iter().any(|x| links.compatible(x, y)));
        changed |= before != a.len() + b.len();
      }
      if !changed { break }
    }

    for house in houses {
      let mut valid = vec![CandidateSet::new(); house.cells.len()];
      for digits in &house.permutations {
        for (set, &digit) in valid.iter_mut().zip(digits) { set.insert(digit); }
      }
      let invalid = solver.cell_candidates_diff(&house.cells, &valid);
      if !invalid.is_empty() {
        return invalid.into_iter().map(|(cell, values)| {
          self.build_simple_solution_step(values, vec![house.area.clone()], vec![cell])
        }).collect()
      }
    }
    vec![]
  }
}
