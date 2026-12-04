Implement MATLAB part 1 against the current checkout, preserving later rows.
Inspect existing gateway, generator and tests before making changes.
Add missing bindings and verification, then run focused tests and the project gate.
Only authorized task paths will change; no publish or git writes.
Existing part 1 and later slice bindings are present; generator and MISS_HIT checks pass. Testing gateway command arity and test-runner failure accounting next.
Added part-1 regression tests first: exact function listing, command arity, C error text, and N-dimensional single broadcasting. Native C build and Rust reference generation succeeded.
