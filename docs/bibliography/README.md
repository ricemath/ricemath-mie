# Source register

Every public function of the covered modules shows where its method comes from and how it works inside.
A gap stays visible until it is closed. Only public academic papers, government publications and open source
works whose licence fits MIT OR Apache-2.0 are sources (owner decision of 2026-12-25, `AGENTS.md`).

Files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`,
  `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date,
  or "no". A check of the data does not show that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list
  of `{work, locator, read, via, role}`; `note`.
  - `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as`
    (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation
  with symbols and units, the steps the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is `definition` or `derived` with the definition or a full derivation in its
section; or another kind with one ref that has a locator and `read` `direct` or `via`; or same-as a complete
function. Fitted coefficients cannot be derived.

A work that nobody read has `read: none` and `locator: "missing"`. Its function stays in the gap list unless a
full derivation makes it `derived` (the work is then `see-also`).

A new public function comes with its entry and its method section (`AGENTS.md`).

Commands:

- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the
  `# References` part of each rustdoc, a Sources line in `docs/pages/functions.md` and one README line.
- `python3 -I tools/bibliography.py --check` runs in `tools/gate.sh`.

The modules that the tool covers are listed in `COVERED` in `tools/bibliography.py`.
