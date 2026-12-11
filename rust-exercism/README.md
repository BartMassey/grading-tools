# Exercism grading

This checker covers the seven exercises in the Rust course's
Exercism assignment. It runs 22 small integration tests, with
several assertions per test. Hello World is a prerequisite and
is not graded.

Requires Python 3.11+ and the stable Rust toolchain. For
`--checks`, install the rustfmt and clippy components too.
No Python packages are required.

## Run

From any directory, check one extracted submission:

```sh
python3 /local/src/grading-tools/rust-exercism/check.py \
    /path/to/submission
```

Check every immediate, non-hidden directory under an extracted
submissions directory, including formatting and lint checks:

```sh
set -o pipefail
python3 /local/src/grading-tools/rust-exercism/check.py \
    --batch --checks --student-tests \
    /path/to/staged 2>&1 | tee /tmp/exercism-grading.log
```

Keep the log outside the submissions directory. The batch
command treats every immediate directory as a submission.
Extract ZIP archives before running the checker.

The runner searches recursively inside each submission for
Cargo packages matching the exercise names. Both hyphens and
underscores are accepted. Wrapper directories such as `rust/`
are fine. Missing or duplicate exercise packages are failures.
Each exercise continues independently if another fails.

The default runs only the instructor tests. `--checks` adds
compiler warning checks, `cargo fmt -- --check`, and clippy
with warnings denied. `--student-tests` also runs the supplied
tests, including documentation tests. All commands use
`cargo +stable`. No nightly toolchain is required.

Other options:

- `--exercise bob`: check only Bob; repeat for several parts.
- `--offline`: use cached Cargo dependencies only.
- `--timeout 120`: limit each Cargo command in seconds.
- `--help`: show all options.

Output includes Cargo diagnostics, named test failures,
per-exercise summaries, and an overall summary. Exit status
is zero only if every requested exercise and check passes.
The tool does not assign numeric grades.

## How it works

Each exercise is copied to a temporary directory, excluding
`target/`, version-control data, and Python caches. A separate
Cargo harness depends on the copied crate through a dependency
alias. The instructor tests run against that library without
injecting files into the submission. Original manifests,
lockfiles, source, tests, and build output are left alone.
Temporary directories are removed after each exercise.

The submitted projects must be self-contained Cargo crates,
as downloaded from Exercism. Dependencies inherited from a
workspace or paths outside a crate need manual preparation.
Cargo may download dependencies to its normal shared cache.
The runner executes submitted Rust code; temporary copying is
for preserving the originals, not process isolation.

This is a standalone companion to `grade-rust.py`: that
runner's batch mode expects a single crate per submission.
Use this checker directly for the seven-crate assignment.

## Coverage and manual review

- Reverse String: empty, ASCII, and Unicode scalar values.
  Optional grapheme-cluster support is not required.
- Difference of Squares: zero, one, and two larger ranges,
  covering all three public functions.
- Prime Factors: unit, prime, repeated and mixed factors,
  including ascending output order.
- Matching Brackets: non-bracket text, nesting, adjacency,
  crossing pairs, and unmatched brackets.
- Collatz Conjecture: zero, one, powers of two, and mixed
  odd/even sequences. Overflow extensions are not required.
- Bob: silence, speech, numbers, questions, shouting,
  shouted questions, and trailing whitespace.
- Robot Simulator: initial state, empty instructions, turns
  in both directions, four movement directions, and a sequence.

Review the homework README, authorship, Rustdoc coverage,
code quality, and submission contents manually. These smoke
tests supplement Exercism's tests; passing them alone does
not establish complete correctness.

API references are the official Exercism Rust exercise
stubs and tests in
[exercism/rust](https://github.com/exercism/rust/tree/main/exercises/practice).
