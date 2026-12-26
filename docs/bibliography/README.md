# Bibliography register

Every public function shows its sources and its method. The statement must be true, so a gap
stays visible until it is closed. `tools/bibliography.py` reads this folder and checks it.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when
  they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`;
  `checked` = where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` =
  `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also.
- `kind` is published (a correlation or standard), textbook, derived (this repository derives it),
  definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`,
  `_propagate`, `_batch`, `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it
  calculates, the equation with symbols and units, the steps the code does, the valid range and
  errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not
  complete. `first-gaps.txt` holds the names at the start; it only gets shorter.
- Written by `--write`: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of the
  rustdoc of each function with an entry, and one line in `README.md`. Do not edit them by hand.

## When a function is complete

- definition or derived: its section has a line that starts with `Definition:` or `Derivation:`
  and gives the definition or the full derivation from stated starting equations; or
- another kind: one ref with a locator (not "missing") and `read` direct or via; or
- same-as a complete function.

Fitted coefficients cannot be derived. A work that nobody read has `read: none` and
`locator: "missing"`.

## Commands

    python3 -I tools/bibliography.py --write
    python3 -I tools/bibliography.py --check

`--check` fails with the name and what to write when: a public function has no entry and is not
on the gap list; a complete function is on the gap list; an incomplete one is not; a gap name is
not in `first-gaps.txt`; a name is not in `src/`; a ref names no work; `via` or a heading is
missing; a direct or via ref has no locator; a spec citation with `work:` says more than the
register; a written file differs from what `--write` gives.
