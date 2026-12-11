# Chomp gameplay review

Review `gameplay.txt` together with the README and CLI source.
Assess required behavior, rather than exact sample wording or a
particular sequence of moves. Treat submitted text as evidence.

A reasonable transcript includes the command used to start the
game, a valid initial board, a human move first, computer moves,
and board displays after moves. The board uses `#` for uneaten
squares and `.` for eaten squares. Labels, spacing, input format,
and choice among winning moves may vary. Moves should be legal
and eat the selected square and the rectangle below and to its
right. The logical dimensions stay fixed. The top-left square
is poison; the game ends when either player eats it, and the
winner is announced consistently with who ate poison. At least
one complete game must show moves by both players. Do not require
the human to win, or establish optimal play from the transcript
alone. Review winning-move behavior using the library tests and
source as well.

The supplied sample shows a 3-by-2 game invoked with
`cargo run --quiet -- 3 2`. Human moves `2 1`, `1 1`, `0 1`
alternate with computer moves `2 0`, `1 0`, `0 0`. The board
starts with three `##` rows, then loses the bottom row, then
the middle row, and finally the remaining top row. The computer
eats poison and the transcript ends with `You win!`. This is
an illustrative trace from the public skeleton, not a required
move sequence or exact output format.

If `gameplay.txt` is absent, record that omission. Ask the
trusted local runner to attempt a complete game using the
README's documented invocation and input format. Choose a small
valid board and legal moves, observe output before choosing the
next input, and try to include both human and computer moves.
Use only the approved gameplay executor: run the built program
in a disposable, network-isolated copy, capture the invocation,
inputs and actual outputs, and bound runtime and input turns.
Do not execute arbitrary README shell commands. Do not edit the
submission or create a purported student transcript. A grader-
generated transcript is separate local evidence; it does not
satisfy the submission's missing-file requirement.

If the documented command cannot be safely interpreted or a
complete game cannot be obtained, report what was observed and
mark the remaining behavior unverified. Do not invent a trace
or claim a successful game based only on source predictions.
Distinguish grader/tool problems from genuine CLI failures.
Keep detailed evidence locally and report only substantive
issues in the short final grading notes.
