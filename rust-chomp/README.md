# Chomp instructor tests

Eight small library tests for the current fallible `chomp_ai`
interface. They repeat the two supplied tests and check board
queries, moves, clone independence, poison behavior and two
additional winning positions. Tests
use the public API, without requiring a board representation.
No dependencies or exhaustive game-tree testing.

Run from a disposable copy of the submitted Cargo project:

    python3 /local/src/grading-tools/grade-rust.py -T -t rust-chomp

The grader inserts the test target in Cargo.toml and copies
`grading-tests.rs`; preserve the original submission. Keep
submitted and instructor test results distinct. The supplied
`gameplay-review.md` is for the local qualitative grading stage;
its fallback gameplay executor is not implemented by this suite.
