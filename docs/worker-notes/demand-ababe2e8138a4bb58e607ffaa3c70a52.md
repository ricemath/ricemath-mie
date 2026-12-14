I will inspect the plan and the scalar batch decision before making SIMD changes.
I will preserve scalar operation order and default-build safety if AVX2 kernels are warranted.
I will add focused bit-equality checks, then run the declared gate.
The task explicitly permits stopping unchanged if part 1 found no function gains.
Part 1 supplies three Rayleigh scalar kernels and no no-gain decision; the new dispatch test currently fails because simd is absent. Next I will add typed AVX2 lanes with scalar validation and remainder handling.
AVX2 fixture parity passes for both precisions. Added runtime detection, a forced-scalar environment hook, no_std fallback and gate coverage. Next I will check lint and mixed-lane edge cases before the full gate.
Clippy initially found a wildcard import and a safety comment separated by formatting; both are fixed. Focused AVX2 tests now pass, including mixed branches, invalid lanes, overflow, subnormals and vector tails (0.21 seconds). Starting the full declared gate.
The gate has passed prerequisites, package checks, fixture hashes, specs and API documentation. SIMD changes add no dependency and leave Cargo.lock unchanged; the default build still forbids unsafe code.
