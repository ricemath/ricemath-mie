I will inspect the plan and the current row-cap wording, then make the requested change if needed.
The task limits edits to the cap and requires the repository gate to finish green.
The cap already reads 800 in AGENTS.md, so I will verify whether any other in-scope checker expects 400.
Then I will run the gate and record the result here.
The exact 800-line cap was already present, and no in-scope checker refers to a 400-line cap.
The gate passed fixture, spec, and rustdoc checks, then stopped because cargo is not installed/on PATH.
No AGENTS.md edit was needed; the requested content is already satisfied. I will report the gate limitation.
