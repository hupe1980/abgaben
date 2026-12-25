# AGENTS.md

German energy levies and taxes by year as a `no_std` Rust library. One crate, one dependency.

| Path | What |
|---|---|
| `src/lib.rs` | `Rate`, `Source`, `Unit`, `Error`, the table lookup |
| `src/taxes.rs`, `src/levies.rs`, `src/concession.rs`, `src/carbon.rs` | the figures |
| `src/fuel.rs` | `Fuel`: natural gas, heating oil, liquid gas |
| `tests/rates.rs` | every figure typed a second time from the publication |
| `examples/rates.rs`, `examples/json.rs` | write every figure as `RATES.md` and as `site/static/figures.json` |
| `tools/check_sources.py` | reads the official pages and each law's last amendment again and compares; `DUE` lists the publications awaited |
| `site/` | the website (Zola), in English (`x.md`) and German (`x.de.md`); both must state the same numbers |

`just ci` runs everything CI runs; `just sources` runs the check against the official pages (before every release: GitHub's machines cannot read all of them); `just rates-write`
writes `RATES.md` and `figures.json` again after a change to a table; `just site` serves the website.

GitHub stops scheduled runs in a public repository after 60 days without activity, and a year can be that quiet. Before
25 October and 10 December: `gh workflow enable sources.yml && gh workflow run sources.yml`.

## Rules

1. **Read the publication, not another table.** A figure comes from the law or the operators' page, with the date it was
   read. Trade press may only confirm it.
2. **No guesses.** A year without a publication is `Error::NoData`. A draft law is not a law. Two exceptions, each
   with a `reservation` that says so and an entry in `DUE`: a figure the law fully determines from results an
   authority has already published, before the authority states it; a figure from a law both chambers have passed,
   before it is promulgated, naming its Drucksache.
3. **A new year touches five places:** the table, the year range in the docs, `tests/rates.rs`,
   `tools/check_sources.py` (with `NEXT` and `DUE`) and the generated `RATES.md`, its copies in `site/includes/` and `figures.json` (`just rates-write`).
4. **Exact.** No floats in `src/`. Never round: a result that would need rounding is an error.
5. **Small.** Figures only: no bill, no exemptions, no value added tax, no I/O, no clock.
6. Published text cites public sources only.
