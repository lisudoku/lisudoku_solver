use lisudoku_solver::{
  solver::logical::LogicalSolver,
  types::{Grid, SolutionType, SudokuConstraints},
};
use std::{env, fs, thread, time::Instant};

fn parse(input: &str) -> Result<Vec<String>, String> {
  let mut puzzles = Vec::new();
  for (index, line) in input.lines().enumerate() {
    let line = line.trim();
    if line.is_empty() { continue }
    if line.len() != 81 || !line.bytes().all(|c| c.is_ascii_digit() || c == b'.') {
      return Err(format!("Expected 81 digits or dots on line {}", index + 1));
    }
    puzzles.push(line.replace('.', "0"));
  }
  if puzzles.is_empty() { return Err("No puzzles found".into()) }
  Ok(puzzles)
}

fn valid_completion(givens: &str, grid: &Grid) -> bool {
  let mut rows = [0u16; 9];
  let mut columns = [0u16; 9];
  let mut boxes = [0u16; 9];
  for (i, given) in givens.bytes().enumerate() {
    let (r, c) = (i / 9, i % 9);
    let value = grid[r][c];
    if !(1..=9).contains(&value) || (given != b'0' && (given - b'0') as u32 != value) {
      return false
    }
    let bit = 1 << value;
    let b = 3 * (r / 3) + c / 3;
    if (rows[r] | columns[c] | boxes[b]) & bit != 0 { return false }
    rows[r] |= bit;
    columns[c] |= bit;
    boxes[b] |= bit;
  }
  true
}

fn solve(puzzle: &str) -> Result<bool, String> {
  let constraints = SudokuConstraints::new(9).with_fixed_numbers_grid_string(puzzle);
  let result = LogicalSolver::new(constraints).solve();
  match result.solution_type {
    SolutionType::Partial => Ok(false),
    SolutionType::Full if result.solution.as_ref().is_some_and(|g| valid_completion(puzzle, g)) => Ok(true),
    _ => Err(format!("Invalid result for {puzzle}")),
  }
}

fn main() -> Result<(), String> {
  let file = env::args_os().nth(1).ok_or("Usage: top1465 <puzzle-file>")?;
  let puzzles = parse(&fs::read_to_string(file).map_err(|e| e.to_string())?)?;
  let threads = thread::available_parallelism().map_or(1, usize::from);
  let start = Instant::now();
  let solved = thread::scope(|scope| {
    let jobs: Vec<_> = puzzles.chunks(puzzles.len().div_ceil(threads)).map(|chunk| {
      scope.spawn(move || chunk.iter().try_fold(0, |n, puzzle| {
        solve(puzzle).map(|full| n + usize::from(full))
      }))
    }).collect();
    jobs.into_iter().map(|job| job.join().unwrap()).sum::<Result<usize, String>>()
  })?;
  let total = puzzles.len();
  println!("Logical solver: {solved}/{total} ({:.2}%), {} partial, {:.2?}",
    100.0 * solved as f64 / total as f64, total - solved, start.elapsed());
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn accepts_dot_and_zero_blanks_but_rejects_malformed_rows() {
    assert_eq!(parse(&format!("\n{}\r\n{}\n", ".".repeat(81), "0".repeat(81))).unwrap(),
      vec!["0".repeat(81); 2]);
    for invalid in ["".to_string(), ".".repeat(80), "x".repeat(81), "1".repeat(82)] {
      assert!(parse(&invalid).is_err());
    }
  }

  #[test]
  fn only_counts_valid_full_solutions() {
    let puzzle = "534678912672195348198342567859761423426853791713924856961537284287419635345286179";
    assert_eq!(solve(&puzzle.replacen('5', "0", 1)), Ok(true));
    let empty = "0".repeat(81);
    assert!(!valid_completion(&empty, &Grid::from_string(&"1".repeat(81))));
    assert!(!valid_completion(&"1".repeat(81), &Grid::from_string(puzzle)));
  }
}
