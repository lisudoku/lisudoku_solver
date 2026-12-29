use crate::{solver::logical::{logical_solver::LogicalSolver, techniques::TechniqueKind}, types::{CellPosition, FixedNumber, Grid, KropkiDot, SolutionType, SudokuConstraints}};
use ntest::timeout;

// https://gp.worldpuzzle.org/sites/default/files/Puzzles/2023/2023_SudokuRound1_IB.pdf
#[test]
#[timeout(6000)]
fn solves_kropki_9x9_gp_2023_round_1_ib_puzzle() {
  let grid_size = 9;
  let constraints = SudokuConstraints::new(grid_size)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 2), CellPosition::new(0, 3)),
        KropkiDot::double(CellPosition::new(1, 0), CellPosition::new(2, 0)),
        KropkiDot::double(CellPosition::new(2, 1), CellPosition::new(3, 1)),
        KropkiDot::consecutive(CellPosition::new(0, 4), CellPosition::new(1, 4)),
        KropkiDot::consecutive(CellPosition::new(2, 3), CellPosition::new(2, 4)),
        KropkiDot::double(CellPosition::new(0, 3), CellPosition::new(0, 4)),
        KropkiDot::double(CellPosition::new(2, 3), CellPosition::new(3, 3)),
        KropkiDot::consecutive(CellPosition::new(0, 7), CellPosition::new(1, 7)),
        KropkiDot::consecutive(CellPosition::new(1, 8), CellPosition::new(2, 8)),
        KropkiDot::consecutive(CellPosition::new(2, 6), CellPosition::new(2, 7)),
        KropkiDot::consecutive(CellPosition::new(2, 6), CellPosition::new(3, 6)),
        KropkiDot::consecutive(CellPosition::new(4, 1), CellPosition::new(4, 2)),
        KropkiDot::consecutive(CellPosition::new(4, 2), CellPosition::new(4, 3)),
        KropkiDot::consecutive(CellPosition::new(5, 0), CellPosition::new(5, 1)),
        KropkiDot::double(CellPosition::new(3, 2), CellPosition::new(3, 3)),
        KropkiDot::double(CellPosition::new(5, 0), CellPosition::new(6, 0)),
        KropkiDot::consecutive(CellPosition::new(4, 3), CellPosition::new(5, 3)),
        KropkiDot::consecutive(CellPosition::new(5, 3), CellPosition::new(5, 4)),
        KropkiDot::consecutive(CellPosition::new(5, 5), CellPosition::new(5, 6)),
        KropkiDot::consecutive(CellPosition::new(5, 5), CellPosition::new(6, 5)),
        KropkiDot::double(CellPosition::new(4, 3), CellPosition::new(4, 4)),
        KropkiDot::double(CellPosition::new(5, 4), CellPosition::new(5, 5)),
        KropkiDot::consecutive(CellPosition::new(3, 7), CellPosition::new(4, 7)),
        KropkiDot::consecutive(CellPosition::new(5, 6), CellPosition::new(6, 6)),
        KropkiDot::double(CellPosition::new(3, 8), CellPosition::new(4, 8)),
        KropkiDot::double(CellPosition::new(4, 7), CellPosition::new(4, 8)),
        KropkiDot::double(CellPosition::new(4, 7), CellPosition::new(5, 7)),
        KropkiDot::consecutive(CellPosition::new(6, 0), CellPosition::new(6, 1)),
        KropkiDot::consecutive(CellPosition::new(7, 0), CellPosition::new(7, 1)),
        KropkiDot::consecutive(CellPosition::new(8, 1), CellPosition::new(8, 2)),
        KropkiDot::consecutive(CellPosition::new(6, 4), CellPosition::new(6, 5)),
        KropkiDot::consecutive(CellPosition::new(6, 5), CellPosition::new(6, 6)),
        KropkiDot::consecutive(CellPosition::new(7, 3), CellPosition::new(7, 4)),
        KropkiDot::consecutive(CellPosition::new(7, 5), CellPosition::new(8, 5)),
        KropkiDot::double(CellPosition::new(6, 4), CellPosition::new(7, 4)),
        KropkiDot::double(CellPosition::new(6, 5), CellPosition::new(7, 5)),
        KropkiDot::double(CellPosition::new(7, 5), CellPosition::new(7, 6)),
        KropkiDot::consecutive(CellPosition::new(6, 6), CellPosition::new(7, 6)),
        KropkiDot::consecutive(CellPosition::new(6, 7), CellPosition::new(7, 7)),
        KropkiDot::consecutive(CellPosition::new(7, 6), CellPosition::new(8, 6)),
        KropkiDot::consecutive(CellPosition::new(8, 7), CellPosition::new(8, 8)),
        KropkiDot::double(CellPosition::new(6, 6), CellPosition::new(6, 7)),
      ]
    )
    .with_kropki_negative();

  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 7, 5, 2, 3, 6, 8, 1, 4, 9 ],
      vec![ 4, 9, 6, 1, 7, 2, 8, 5, 3 ],
      vec![ 8, 3, 1, 4, 5, 9, 6, 7, 2 ],
      vec![ 1, 6, 4, 2, 9, 5, 7, 3, 8 ],
      vec![ 5, 8, 7, 6, 3, 1, 9, 2, 4 ],
      vec![ 3, 2, 9, 7, 8, 4, 5, 1, 6 ],
      vec![ 6, 7, 5, 9, 2, 3, 4, 8, 1 ],
      vec![ 2, 1, 8, 5, 4, 6, 3, 9, 7 ],
      vec![ 9, 4, 3, 8, 1, 7, 2, 6, 5 ],
    ])
  );
  insta::assert_yaml_snapshot!("solves_kropki_9x9_gp_2023_round_1_ib_puzzle", result.steps);
}

// https://ukpuzzles.org/file_download.php?fileid=247&md5=c200e06d8822177932d906103919ceba
#[test]
fn solves_kropki_9x9_ukpuzzles_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers(
      [
        FixedNumber::new(0, 3, 4),
        FixedNumber::new(0, 4, 3),
        FixedNumber::new(3, 4, 4),
        FixedNumber::new(3, 8, 1),
        FixedNumber::new(4, 0, 8),
        FixedNumber::new(4, 3, 6),
        FixedNumber::new(4, 5, 3),
        FixedNumber::new(4, 8, 4),
        FixedNumber::new(5, 0, 4),
        FixedNumber::new(5, 4, 5),
        FixedNumber::new(8, 4, 6),
        FixedNumber::new(8, 5, 5),
      ]
    )
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(1, 0), CellPosition::new(1, 1)),
        KropkiDot::consecutive(CellPosition::new(1, 1), CellPosition::new(1, 2)),
        KropkiDot::consecutive(CellPosition::new(1, 5), CellPosition::new(2, 5)),
        KropkiDot::consecutive(CellPosition::new(2, 5), CellPosition::new(3, 5)),
        KropkiDot::consecutive(CellPosition::new(0, 7), CellPosition::new(1, 7)),
        KropkiDot::consecutive(CellPosition::new(1, 7), CellPosition::new(2, 7)),
        KropkiDot::consecutive(CellPosition::new(3, 1), CellPosition::new(3, 2)),
        KropkiDot::consecutive(CellPosition::new(3, 2), CellPosition::new(3, 3)),
        KropkiDot::consecutive(CellPosition::new(5, 3), CellPosition::new(6, 3)),
        KropkiDot::consecutive(CellPosition::new(6, 3), CellPosition::new(7, 3)),
        KropkiDot::consecutive(CellPosition::new(5, 5), CellPosition::new(5, 6)),
        KropkiDot::consecutive(CellPosition::new(5, 6), CellPosition::new(5, 7)),
        KropkiDot::consecutive(CellPosition::new(6, 1), CellPosition::new(7, 1)),
        KropkiDot::consecutive(CellPosition::new(7, 1), CellPosition::new(8, 1)),
        KropkiDot::consecutive(CellPosition::new(7, 6), CellPosition::new(7, 7)),
        KropkiDot::consecutive(CellPosition::new(7, 7), CellPosition::new(7, 8)),
      ]
    );

  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 7, 6, 9, 4, 3, 2, 1, 5, 8 ],
      vec![ 1, 2, 3, 5, 8, 6, 9, 4, 7 ],
      vec![ 5, 4, 8, 9, 1, 7, 6, 3, 2 ],
      vec![ 9, 5, 6, 7, 4, 8, 3, 2, 1 ],
      vec![ 8, 1, 7, 6, 2, 3, 5, 9, 4 ],
      vec![ 4, 3, 2, 1, 5, 9, 8, 7, 6 ],
      vec![ 6, 9, 5, 2, 7, 1, 4, 8, 3 ],
      vec![ 2, 8, 1, 3, 9, 4, 7, 6, 5 ],
      vec![ 3, 7, 4, 8, 6, 5, 2, 1, 9 ],
    ])
  );
  insta::assert_yaml_snapshot!(result.steps);
}

// 2023 Sudoku GP Round 1
#[test]
#[timeout(6000)]
fn solves_kropki_9x9_gp_2023_round_1_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(1, 1), CellPosition::new(2, 1)),
        KropkiDot::double(CellPosition::new(2, 0), CellPosition::new(2, 1)),
        KropkiDot::double(CellPosition::new(2, 0), CellPosition::new(3, 0)),
        KropkiDot::consecutive(CellPosition::new(2, 3), CellPosition::new(3, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 5), CellPosition::new(3, 5)),
        KropkiDot::double(CellPosition::new(1, 4), CellPosition::new(2, 4)),
        KropkiDot::consecutive(CellPosition::new(0, 7), CellPosition::new(1, 7)),
        KropkiDot::consecutive(CellPosition::new(1, 7), CellPosition::new(1, 8)),
        KropkiDot::consecutive(CellPosition::new(2, 7), CellPosition::new(3, 7)),
        KropkiDot::double(CellPosition::new(0, 6), CellPosition::new(0, 7)),
        KropkiDot::double(CellPosition::new(1, 6), CellPosition::new(2, 6)),
        KropkiDot::double(CellPosition::new(1, 8), CellPosition::new(2, 8)),
        KropkiDot::consecutive(CellPosition::new(3, 0), CellPosition::new(4, 0)),
        KropkiDot::consecutive(CellPosition::new(4, 1), CellPosition::new(5, 1)),
        KropkiDot::consecutive(CellPosition::new(5, 0), CellPosition::new(5, 1)),
        KropkiDot::consecutive(CellPosition::new(5, 1), CellPosition::new(6, 1)),
        KropkiDot::consecutive(CellPosition::new(5, 2), CellPosition::new(5, 3)),
        KropkiDot::double(CellPosition::new(3, 2), CellPosition::new(4, 2)),
        KropkiDot::double(CellPosition::new(5, 2), CellPosition::new(6, 2)),
        KropkiDot::consecutive(CellPosition::new(4, 3), CellPosition::new(5, 3)),
        KropkiDot::consecutive(CellPosition::new(4, 5), CellPosition::new(5, 5)),
        KropkiDot::consecutive(CellPosition::new(5, 5), CellPosition::new(5, 6)),
        KropkiDot::double(CellPosition::new(3, 4), CellPosition::new(4, 4)),
        KropkiDot::double(CellPosition::new(5, 4), CellPosition::new(6, 4)),
        KropkiDot::consecutive(CellPosition::new(3, 7), CellPosition::new(4, 7)),
        KropkiDot::consecutive(CellPosition::new(5, 7), CellPosition::new(5, 8)),
        KropkiDot::consecutive(CellPosition::new(5, 8), CellPosition::new(6, 8)),
        KropkiDot::double(CellPosition::new(3, 6), CellPosition::new(4, 6)),
        KropkiDot::consecutive(CellPosition::new(6, 1), CellPosition::new(7, 1)),
        KropkiDot::consecutive(CellPosition::new(7, 2), CellPosition::new(7, 3)),
        KropkiDot::consecutive(CellPosition::new(8, 1), CellPosition::new(8, 2)),
        KropkiDot::consecutive(CellPosition::new(8, 2), CellPosition::new(8, 3)),
        KropkiDot::double(CellPosition::new(6, 2), CellPosition::new(6, 3)),
        KropkiDot::double(CellPosition::new(7, 2), CellPosition::new(8, 2)),
        KropkiDot::consecutive(CellPosition::new(6, 5), CellPosition::new(6, 6)),
        KropkiDot::consecutive(CellPosition::new(8, 3), CellPosition::new(8, 4)),
        KropkiDot::consecutive(CellPosition::new(6, 7), CellPosition::new(7, 7)),
        KropkiDot::consecutive(CellPosition::new(8, 6), CellPosition::new(8, 7)),
        KropkiDot::double(CellPosition::new(7, 7), CellPosition::new(7, 8)),
        KropkiDot::double(CellPosition::new(7, 8), CellPosition::new(8, 8)),
      ]
    )
    .with_kropki_negative();

  let mut solver = LogicalSolver::new(constraints);
  let result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid(vec![
      vec![ 6, 1, 5, 3, 7, 2, 8, 4, 9 ],
      vec![ 8, 3, 7, 1, 4, 9, 2, 5, 6 ],
      vec![ 2, 4, 9, 5, 8, 6, 1, 7, 3 ],
      vec![ 4, 9, 1, 6, 2, 7, 3, 8, 5 ],
      vec![ 3, 5, 2, 8, 1, 4, 6, 9, 7 ],
      vec![ 7, 6, 8, 9, 3, 5, 4, 1, 2 ],
      vec![ 5, 7, 4, 2, 6, 8, 9, 3, 1 ],
      vec![ 1, 8, 6, 7, 9, 3, 5, 2, 4 ],
      vec![ 9, 2, 3, 4, 5, 1, 7, 6, 8 ],
    ])
  );
  insta::assert_yaml_snapshot!("solves_kropki_9x9_gp_2023_round_1_puzzle", result.steps);
}

// https://lisudoku.xyz/solver?import=N4Ig5gTglgJgylAXgUxALgJwBoQGsID2ADrlACIEAuAzugNqgDGyANiwIzpMEvrs6EA7ugAMAXxzM2AJi4hGPdNIEFhacThhUAKgE8iqNCADCBAHbVkjAK6UoAN1QSmrDnIW80AZhVqN811k0bk8fECE%2BCRAtSj0DdBAKawAjFicsFzZOYPlFNAA2X1EoqRYgkPQAdiL1KJi4wxNzSxs7RxBnAKz3PIAOGv9S8tzPfvDVSM0dfUbTCytbB3TMtxyPURr2EsCez35xtS2p2JmEpNTlrtWK9U3tmV2Ng6U66fijc7SOjKvsm%2F2Imgjldhus0MpnkDXid3k15q0lt8Vn8Rnw7pIdms8gCJuDoQ0EnMWot2p1SiiwRDAcCho9vOjom9Zs0Fm1LuS6WFqfcypyatJ8acjETWYiya4KXlqpCaZibtLAQLjgThSyEaSfhysZ4qbilSC6bq1F5BbDPuyJXzIfradr0FzcSblUK4cS2UjfnSAKz8nmgvI%2ByFOxkw5nwkkW7p2tAKvV%2Bumx42msNusWay3RnFJjEPaNG%2B3JwlqiMerU3B3Zg3RgAsNWD9RdIvVkeuqPpQfj0Yr6GrhY%2BBBSX3FUZugcBwdto5qvedsKbJeHrbBhQ7Od50ZXgJnIZVrtFGuRdJE087%2FxPs5T%2B5bkr256rN3zaG3DbNA4upYz5bvk7b3bQXr7Pdmw%2FEc2zGLdTzAmoAIvItw3dRcbzRSEYPvNss3QfJAPnBD01AyloMgsE%2F1Ql9L2AxC6VrFCiIDQjYNVeC00PDd6LQsFE3QUimTON8hzwpc8k3XFUJ%2FZcaiwhigIXASkLQcCRNo0YJOw4tcJYs9IUk9i8kfbSyLg1MD09VitKUqoVKk80QMEzxhLUbSxKEmpKlUpjjLLNtOIKcyYxctyjOvI9%2FLXf1b0hVypJw5iTJuY8It8%2BLAV6AKrxsuSMJjXzH0indGzUmLPOIkKdNCGoUqigqPM%2FNtqMBXKnM8OrcQqvK5yqoLowUtQGrlKDIVagzGMC9KrWS3zmrUQaeP7QdOqnAbfPs9BptDQy0rEABdMQgA
#[test]
#[timeout(5_000)]
fn solves_kropki_9x9_lisudoku_puzzle() {
  let constraints = SudokuConstraints::new(9)
    .with_kropki_dots(
      [
        KropkiDot::consecutive(CellPosition::new(0, 1), CellPosition::new(0, 2)),
        KropkiDot::double(CellPosition::new(0, 3), CellPosition::new(1, 3)),
        KropkiDot::consecutive(CellPosition::new(0, 6), CellPosition::new(0, 7)),
        KropkiDot::consecutive(CellPosition::new(0, 8), CellPosition::new(1, 8)),
        KropkiDot::double(CellPosition::new(1, 0), CellPosition::new(1, 1)),
        KropkiDot::double(CellPosition::new(1, 0), CellPosition::new(2, 0)),
        KropkiDot::consecutive(CellPosition::new(1, 1), CellPosition::new(1, 2)),
        KropkiDot::consecutive(CellPosition::new(1, 1), CellPosition::new(2, 1)),
        KropkiDot::consecutive(CellPosition::new(1, 2), CellPosition::new(1, 3)),
        KropkiDot::consecutive(CellPosition::new(1, 3), CellPosition::new(2, 3)),
        KropkiDot::consecutive(CellPosition::new(1, 7), CellPosition::new(2, 7)),
        KropkiDot::double(CellPosition::new(2, 2), CellPosition::new(3, 2)),
        KropkiDot::consecutive(CellPosition::new(2, 3), CellPosition::new(3, 3)),
        KropkiDot::consecutive(CellPosition::new(2, 5), CellPosition::new(3, 5)),
        KropkiDot::consecutive(CellPosition::new(2, 7), CellPosition::new(3, 7)),
        KropkiDot::consecutive(CellPosition::new(3, 1), CellPosition::new(3, 2)),
        KropkiDot::consecutive(CellPosition::new(3, 3), CellPosition::new(3, 4)),
        KropkiDot::double(CellPosition::new(3, 3), CellPosition::new(4, 3)),
        KropkiDot::consecutive(CellPosition::new(3, 5), CellPosition::new(4, 5)),
        KropkiDot::consecutive(CellPosition::new(3, 6), CellPosition::new(4, 6)),
        KropkiDot::consecutive(CellPosition::new(4, 0), CellPosition::new(4, 1)),
        KropkiDot::double(CellPosition::new(4, 1), CellPosition::new(4, 2)),
        KropkiDot::consecutive(CellPosition::new(4, 3), CellPosition::new(5, 3)),
        KropkiDot::consecutive(CellPosition::new(4, 8), CellPosition::new(5, 8)),
        KropkiDot::consecutive(CellPosition::new(5, 1), CellPosition::new(6, 1)),
        KropkiDot::consecutive(CellPosition::new(5, 2), CellPosition::new(5, 3)),
        KropkiDot::consecutive(CellPosition::new(5, 4), CellPosition::new(5, 5)),
        KropkiDot::double(CellPosition::new(5, 6), CellPosition::new(5, 7)),
        KropkiDot::consecutive(CellPosition::new(5, 6), CellPosition::new(6, 6)),
        KropkiDot::consecutive(CellPosition::new(5, 8), CellPosition::new(6, 8)),
        KropkiDot::consecutive(CellPosition::new(6, 1), CellPosition::new(6, 2)),
        KropkiDot::double(CellPosition::new(6, 6), CellPosition::new(6, 7)),
        KropkiDot::consecutive(CellPosition::new(6, 6), CellPosition::new(7, 6)),
        KropkiDot::consecutive(CellPosition::new(6, 7), CellPosition::new(7, 7)),
        KropkiDot::consecutive(CellPosition::new(7, 0), CellPosition::new(7, 1)),
        KropkiDot::consecutive(CellPosition::new(7, 0), CellPosition::new(8, 0)),
        KropkiDot::consecutive(CellPosition::new(7, 1), CellPosition::new(7, 2)),
        KropkiDot::consecutive(CellPosition::new(7, 3), CellPosition::new(8, 3)),
        KropkiDot::consecutive(CellPosition::new(7, 4), CellPosition::new(8, 4)),
        KropkiDot::consecutive(CellPosition::new(7, 8), CellPosition::new(8, 8)),
        KropkiDot::double(CellPosition::new(8, 3), CellPosition::new(8, 4)),
        KropkiDot::consecutive(CellPosition::new(8, 5), CellPosition::new(8, 6)),
      ]
    );

  let mut solver = LogicalSolver::new(constraints).with_enriched_steps(true);
  let mut result = solver.solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  assert_eq!(
    result.solution.unwrap(),
    Grid::from_string("
      165374982
      487629153
      293581647
      976452831
      542813796
      318967425
      821795364
      654138279
      739246518
    "),
  );
  assert!(result.steps.iter().any(|step| step.technique_kind == TechniqueKind::KropkiCommonPeerElimination));
  // Check no duplicate eliminations
  // TODO: extract to helper function, but not sure
  for (prev_index, [prev_step, step]) in result.steps.array_windows().enumerate() {
    if step.technique_kind == TechniqueKind::KropkiAdvancedCandidateUpdate {
      for cell in &step.affected_cells {
        for value in &step.values {
          assert!(
            prev_step.candidates.as_ref().unwrap()[cell.row][cell.col].contains(&value),
            "Step index {}\n{:?}\nCell {} does not have {} as candidate",
            prev_index + 2, step, cell, value,
          );
        }
      }
    }
  }
  for step in &mut result.steps {
    if step.technique_kind != TechniqueKind::CandidateInitialization {
      step.candidates = None;
    }
    step.grid = None;
  }
  insta::assert_yaml_snapshot!("solves_kropki_9x9_lisudoku_puzzle", result.steps);
}
#[test]
fn solves_issue_102() {
  use crate::solver::SolveState;
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      900000000
      030000000
      005000000
      000200000
      020000000
      000500000
      001000000
      060000000
      500000000
    ")
    .with_kropki_negatives(true, false)
    .with_kropki_dots([
      (0, 5, 0, 6), (1, 6, 1, 7), (2, 5, 2, 6), (3, 5, 3, 6),
      (4, 6, 4, 7), (6, 6, 6, 7), (7, 6, 7, 7), (8, 5, 8, 6),
      (1, 8, 2, 8), (3, 4, 4, 4), (4, 8, 5, 8), (5, 7, 6, 7),
      (7, 4, 8, 4),
    ].map(|(r, c, y, x)| KropkiDot::consecutive(CellPosition::new(r, c), CellPosition::new(y, x))));
  let result = LogicalSolver::new(constraints.clone()).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  let grid = result.solution.unwrap();
  assert!(SolveState::from_constraints_and_grid(constraints, grid).check_solved().solved);
}
#[test]
fn solves_issue_114() {
  use crate::solver::SolveState;
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      090201040
      000000000
      200000005
      000080000
      080000070
      000000000
      700090002
      000000000
      060000050
    ")
    .with_kropki_negatives(true, false)
    .with_kropki_dots([
      (1, 3, 2, 3), (7, 3, 8, 3), (1, 4, 2, 4), (7, 4, 8, 4),
      (1, 5, 2, 5), (7, 5, 8, 5), (2, 5, 2, 6), (3, 5, 3, 6),
      (4, 5, 4, 6), (5, 5, 5, 6), (6, 5, 6, 6), (7, 5, 7, 6),
      (2, 2, 2, 3), (7, 2, 7, 3), (4, 4, 5, 4), (4, 5, 5, 5),
    ].map(|(r, c, y, x)| KropkiDot::consecutive(CellPosition::new(r, c), CellPosition::new(y, x))));
  let result = LogicalSolver::new(constraints.clone()).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  let grid = result.solution.unwrap();
  assert!(SolveState::from_constraints_and_grid(constraints, grid).check_solved().solved);
}
#[test]
fn solves_issue_52() {
  use crate::solver::SolveState;
  let constraints = SudokuConstraints::new(9)
    .with_fixed_numbers_grid_string("
      000020003
      020000000
      000300080
      800000000
      004000500
      000000007
      070006000
      000000070
      600050000
    ")
    .with_diagonal_nonconsecutive();
  let result = LogicalSolver::new(constraints.clone()).solve();
  assert_eq!(result.solution_type, SolutionType::Full);
  let grid = result.solution.unwrap();
  assert!(SolveState::from_constraints_and_grid(constraints, grid).check_solved().solved);
}
