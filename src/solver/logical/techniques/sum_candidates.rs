use crate::solver::{logical::LogicalSolver, types::CandidateSet};
use crate::types::CellPosition;

impl LogicalSolver {
  /// In a cage (or the remainder of one house) digits are distinct. Two
  /// prefixes using the same digits have the same length and remaining sum,
  /// so their legal suffixes can be shared, even with different cell domains.
  pub(crate) fn detect_invalid_sum_candidates(&self, cells: &[CellPosition], sum: u32) -> Vec<(CellPosition, Vec<u32>)> {
    let domains: Vec<_> = cells.iter().map(|cell| self.state.candidates[cell.row][cell.col]).collect();
    let valid = sum_support(&domains, sum, self.state.puzzle.grid_size);
    self.cell_candidates_diff(cells, &valid)
  }
}

fn sum_support(domains: &[CandidateSet], sum: u32, size: usize) -> Vec<CandidateSet> {
  fn visit(domains: &[CandidateSet], rest: u32, used: usize, memo: &mut [Option<bool>],
           support: &mut [CandidateSet]) -> bool {
    if domains.is_empty() { return rest == 0 }
    if let Some(found) = memo[used] { return found }

    let mut found = false;
    for digit in domains[0] {
      let bit = 1 << (digit - 1);
      if digit > rest || used & bit != 0 { continue }
      if visit(&domains[1..], rest - digit, used | bit, memo, &mut support[1..]) {
        // Visit all successful transitions, not just the first completion.
        support[0].insert(digit);
        found = true;
      }
    }
    memo[used] = Some(found);
    found
  }

  let mut support = vec![CandidateSet::new(); domains.len()];
  let mut memo = vec![None; 1 << size];
  visit(domains, sum, 0, &mut memo, &mut support);
  support
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sum_support_matches_exhaustive_permutations() {
    use itertools::Itertools;
    let domains = [
      CandidateSet::from([1, 2, 3, 4]),
      CandidateSet::from([2, 3, 4]),
      CandidateSet::from([1, 2, 4]),
    ];
    for sum in 0..=13 {
      let mut expected = vec![CandidateSet::new(); 3];
      for digits in (1..=4).permutations(3) {
        if digits.iter().sum::<u32>() != sum { continue }
        if (0..3).all(|i| domains[i].contains(&digits[i])) {
          for i in 0..3 { expected[i].insert(digits[i]); }
        }
      }
      assert_eq!(sum_support(&domains, sum, 4), expected);
    }
  }

  #[test]
  fn eight_cells_summing_to_36_must_use_one_through_eight() {
    let mut domains = [CandidateSet::all_candidates(9); 8];
    domains[0] = CandidateSet::from([1]);
    let supported = sum_support(&domains, 36, 9);
    assert_eq!(supported[0], CandidateSet::from([1]));
    for set in &supported[1..] { assert_eq!(*set, CandidateSet::from([2, 3, 4, 5, 6, 7, 8])); }
  }
}
