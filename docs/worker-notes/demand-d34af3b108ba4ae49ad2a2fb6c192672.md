# Worker notes: MIE-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package @ricemath/mie.
- package.json: drop private, add files/publishConfig/repository/engines; version from root Cargo.toml.
- mie.js/.d.ts: load() with no argument reads the packaged mie.wasm next to mie.js.
- wasm/build-npm.sh builds the module and copies .wasm + licences into wasm/js (git-ignored).
- .github/workflows/npm.yml: trusted publishing on npm-v* tags; wasm/tests/package.mjs packs, installs, loads.

Log:
- read package.json and mie.js; next read replay.mjs, d.ts, gate.sh wasm part.
