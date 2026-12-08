# demand-a81f07c0 MIE-CROSS-1-SVERIF
Plan: read tests/sverif.rs:133 (index_and_size_corners_are_finite_or_no_value), find why it panics under qemu on aarch64/riscv64/s390x.
Times 51-77s under emulation suggest a time limit assert, not a numeric fault; check that first.
Fix the cause without changing fixtures or tolerances; keep tools/gate.sh green.
