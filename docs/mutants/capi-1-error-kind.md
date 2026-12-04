Previously not caught: 1; killed by this row: 1; equivalent: 0.

| Location | Mutation | Evidence |
|---|---|---|
| `capi/src/lib.rs:183`, `rm_mie_error_kind` | Replace the return value with `1` | `every_kind_has_its_exact_numeric_value_and_c_name` and `every_low_byte_is_preserved_and_argument_bits_are_removed` in `capi/tests/mutants_1_error_kind.rs` require kind zero for code zero and preserve every low byte even when argument bits are set, so a constant one fails. |

No equivalent mutant is claimed.

The exported tests check the exact numeric kinds and nul-terminated names for all
six documented kinds, unknown kinds, and codes containing positive and negative
high bits. A separate export test checks exact packed return codes, details,
unchanged output bits on failure, and successful output bits against the core.
Invalid-input and overflow details are checked directly against the core error
fields and reason, with independent checks of numeric zeros and nul padding;
null-pointer details and clearing every detail field on success are also checked.
The private `copy_text_exact_capacity_and_utf8_boundaries` test checks empty and
one-byte buffers, exact capacity, truncation, UTF-8 boundaries, and zero padding.

| Timeout location | Mutation | Termination analysis |
|---|---|---|
| `capi/src/lib.rs:124`, `copy_text` | Replace `len -= 1` with `len /= 1` | The changed loop has no iteration limit and division by one leaves `len` at the same non-boundary byte offset forever; the original loop decreases `len` until at worst zero, which is always a UTF-8 boundary. |

The timeout is not equivalent and is reported separately from the one previously
missed mutant. No production code is changed to address the mutated loop.

Validation with cargo-mutants 27.1.0 found 53 mutants: 45 caught, 7 unviable,
1 timeout, and 0 missed. The constant-one replacement at line 183 was caught.
The timeout was the listed `copy_text` division mutation. Both full passes used
`-j 2` in place of `-j 4` to obey the repository CPU limit. The first pass was
incomplete in practice because temporary storage exhaustion left 51 mutants
unviable; the second pass used `TMPDIR` under `target/` and produced the counts
above. An unviable mutant is not counted as killed or equivalent.

After replacing unchecked slices in the integration-test detail assertions with
checked access, another full pass reproduced 45 caught, 7 unviable, 1 timeout,
and 0 missed in 72 seconds. The timeout was again `copy_text` with `/=`;
the runner stopped that test after its automatically selected 20-second limit.
