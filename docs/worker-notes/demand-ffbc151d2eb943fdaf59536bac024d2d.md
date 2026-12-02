Implement the C API document and runnable example within the six named task paths.
Read repository rules and existing C signatures before writing the example.
Capture example output from a run, add static/shared comparisons to the gate, and verify a deliberate mismatch fails.
Run the project gate and record validation results and added gate time here for the launcher commit.
The new gate step failed as expected before the example existed; signatures and detail rules checked against the header and Rust layer. Writing the C99 example and reference document next.
Example release build passed; captured output inserted directly into docs/c-api.md. Documentation and narrow README/CHANGELOG/PLAN edits are written; checking both link modes and deliberate mismatch next.
Focused gate step passed static/shared output comparisons in 0.399 s added gate time; changing the expected size_parameter to 0 failed with diff (exit 1), correct text restored. Simulated missing cc printed the required skip and GATE GREEN. Launcher commit should include these results.
Full gate is running after focused success (0.399 seconds added). Deliberately changed expected output failed with diff and was restored; simulated absent cc passed its skip branch. README needed a Licence heading above its unchanged licence paragraph.
First full gate failed C lint: macro expansion exceeded cognitive complexity and grouped declarations failed readability. Replaced macro with static check helper and split declarations, keeping example at 58 lines; rerunning gate.
The revised example passes C lint, including clang-tidy; full gate has reached cargo test. Document checks confirm 23 function rows, byte-exact captured output, and the 58-line example limit.
Full gate has passed Rust core tests, README documentation checks, and all 24 C API unit tests including detail layout and thread tests; C fixture replay and remaining no_std/doc checks are in progress.
C fixture replay, C thread tests, Rust doctests, and validation-report comparison passed. The no_std host test build is still running; no implementation changes since the C lint fix.
COMPLETE: nice -n 10 tools/gate.sh exited 0, last line GATE GREEN. Both actual thumbv7em-none-eabihf builds passed; static/shared example outputs matched the document. All task edits finished; launcher commit evidence: deliberate expected-number mismatch failed with diff, restored, added example step measured 0.399 seconds. No git writes or publishing performed.
