# AGENTS.md

German energy levies and taxes by year as a `no_std` Rust library. One crate, one dependency.

| Path | What |
|---|---|
| `src/lib.rs` | `Rate`, `Unit`, `Error`, the table lookup |
| `src/taxes.rs`, `src/levies.rs`, `src/concession.rs`, `src/carbon.rs` | the figures |
| `tests/rates.rs` | every figure typed a second time from the publication |
| `tools/check_sources.py` | reads the official pages again and compares |

`just ci` runs everything CI runs; `just sources` runs the check against the official pages.

## Rules

1. **Read the publication, not another table.** A figure comes from the law or the operators' page, with the date it was
   read. Trade press may only confirm it.
2. **No guesses.** A year without a publication is `Error::NoData`. A draft law is not a law.
3. **A new year touches four places:** the table, the year range in the docs, `tests/rates.rs`, `tools/check_sources.py`.
4. **Exact.** No floats in `src/`. Never round.
5. **Small.** Figures only: no bill, no exemptions, no value added tax, no I/O, no clock.
6. Published text cites public sources only.
