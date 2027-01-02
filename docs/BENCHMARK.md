# Benchmark record (hh-benchmark-v1)

- Project: taiwan-procurement-radar
- Model status: no ML accuracy claim is made by this project, or any
  heuristic/simulation model present has no compatible public benchmark
  identified as of 2027-01-02.
- Benchmark: cannot_judge / n/a — no accuracy, safety, or official-judgement
  claim is based on an unbenchmarked model. Outputs require professional
  judgement; cannot_judge does not mean safe or correct.
- Reproduce: `cargo test` (unit tests only; not an accuracy benchmark).

## Procurement check case set (2027-01-02)
- Deterministic rule check, benchmarked by boundary case set in `cargo test`
  (`check::tests`): tier boundaries at NT$150,000 / 1,500,000 / 10M / 20M /
  50M / 100M / 200M, tender period 14/21/28, bid-bond cap NT$50M,
  GPA annex1 NT$5,450,000 boundary, subject/annex exclusions,
  unknown input -> cannot_judge, OCDS missing-field declaration.
- Result: 16/16 tests pass (2027-01-02, Omarchy). No ML accuracy claim;
  legal correctness requires professional judgement.
