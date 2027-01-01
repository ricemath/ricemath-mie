I will check the repository rules and the verification followups before changing code.
This attempt targets the reported redundant complex conversion in the fresh-point generator.
I will preserve the existing verification work and run focused checks for the changed generator.
The full project gate is reserved for the factory, as required by this packet.
Reproduced FURB123 before the edit; removed only the redundant complex conversion. Refurb and focused ruff passed. mw-test could not collect Rust tests because it supplied --collect-only to cargo; next run the named Rust test directly.
