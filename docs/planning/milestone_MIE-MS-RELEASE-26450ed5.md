# Milestone MIE-MS-RELEASE-26450ed5: Release: the next version

- MIE-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/mie: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 21209e81de34005920233f260a7c5187bddda543
- MIE-PYTHON-PYO3-PYRMMIE | Python pyrmmie by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - MIE-PYTHON-PYO3-PYRMMIE-1 | pyrmmie pyo3 (a): Cargo package python/pyo3 and exception classes | 056bc0452fd099c65dc506ac47a66325ccdc4409
    - MIE-PYTHON-WHEEL-PYRMMIE | Python wheel pyrmmie: the Rust C library inside a platform wheel, import package pyrmmie, gate step, wheel workflow | 02258544ecfc7647291785412a6612018248405a
  - MIE-PYTHON-PYO3-PYRMMIE-2 | pyrmmie pyo3 (b): every public function by source module, with signature parity test and stubs | e5934aedb1ee19ec590813ebe561d1bbfcaed208
  - MIE-PYTHON-PYO3-PYRMMIE-3 | pyrmmie pyo3 (c): replay through pyo3, maturin wheel switch, workflow, gate wheel step and docs | aace843ce2456a3fcd2c4c35088384584770d916
