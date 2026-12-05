# Handoff 01 — Take calamine 0.39

**Unit:** release-3.7.0 01. **Added 2026-12-05.** **Scoped by:** the architect.
**Semver: minor (3.7.0), authorized by the owner 2026-12-06.** Stamp `version = "3.7.0"` and the
changelog heading `[3.7.0]` in the working tree. **The cut (commit of the release files, tag, push,
publish) is the owner's.**
**Asked for by:** ForskScope, whose `cargo audit` gate is red on this advisory (its F252).

## Why

`RUSTSEC-2026-0628` (issued 2026-11-24, CVSS 7.5, availability only): calamine before 0.39.0 can be
made to panic or exhaust memory by crafted `.xls`, `.xlsb` and `.ods` files. The defects are in the
BIFF, XLSB and ODS record parsers. Patched in 0.39.0 (2026-11-29). **Every consumer's audit gate
fails on our 3.6.1 until we move.**

**Reachability, as far as I can establish:** `src/` opens workbooks only through `calamine::Xlsx`
(`src/open.rs`, `src/error.rs`); it never calls `Xls::new`, `Xlsb::new`, `Ods::new` or
`open_workbook_auto`. **Verify that, and record it** (Required 6). Don't claim more than the grep
shows: the shared helpers the advisory names (`read_u16` and friends) are calamine-internal, and we
don't audit calamine.

## What I measured (a scratch clone, not your tree)

- `calamine = "0.39"`, then `cargo update -p calamine` and `cargo update -p calamine@0.38.0`: **one
  calamine, 0.39.0.** The second command moves the bench-only `sheets-diff 1.2.0`'s copy too, which
  `Cargo.toml`'s comment says must share ours. New in the lock: `cfb` 0.16.0, `fnv` 1.0.7, `uuid`
  1.26.1, `web-time` 1.1.0.
- **calamine 0.39 requires Rust 1.89.** Our MSRV is 1.88.0, so it rises. 2.3.0 raised the MSRV in a
  minor; that's the precedent for 3.7.0.
- **One compile error:** `src/normalize.rs:97`. `CellErrorType` is now `#[non_exhaustive]` and has new
  variants: `Spill`, `Calc`, `Blocked`, `Unknown`, `Field`, `Connect`, `Busy`, `Python`, and
  `Other(String)` for any value calamine doesn't recognize. **In XLSX, an unrecognized error value
  used to fail the whole sheet; now it reads** (calamine's changelog, PR #793).
- With a temporary wildcard arm, **the suite passed except `tests/f133_claim_each_new_sheet_once.rs`**
  (2 of 2 fail): its fuzzer-mutated fixture is now refused, `ReadSheet … MalformedSheet … header
  inconsistency detected: last modified time mismatch for 'xl/worksheets/sheet1.xml'`. calamine says
  0.39 "may … now reject a file that it parsed previously".
- **Not run:** `deny`, `versions`, fuzz, `public-api`, `msrv`, doctests.

## Required implementation

**0. Make cargo work in this clone.** It sits under ForskScope's workspace root, and cargo refuses to
build it there. Add `exclude = [".git-exclude"]` to **ForskScope's** root `[workspace]`, one commit on
ForskScope's local `main`; confirm `cargo metadata` lists the same seven members. I push it.

**1. The bump:** the manifest line, both `cargo update` commands, `rust-version = "1.89"` and the CI
`msrv` job's toolchain. **Nothing else moves** unless calamine pulls it; report every lockfile
change, the fuzz lockfile included.

**2. `CellError`: one variant per new kind. The design is mine.** `model.rs` states the crate's rule:
a new kind "is added as its own variant (the enum is `#[non_exhaustive]`), not as a fallback". So:
- add `Spill`, `Calc`, `Blocked`, `Unknown`, `Field`, `Connect`, `Busy`, `Python`, each displayed as
  Excel writes it (`#SPILL!`, `#CALC!`, …, matching calamine's own `Display`);
- calamine's `Other(s)` maps to our `Other(s)`, unchanged;
- **a wildcard arm for a future calamine variant** maps to `Other(e.to_string())`, with a comment
  saying why it exists;
- **`Other`'s doc comment is now false** ("Cannot occur"). Rewrite it: it occurs for an error value
  calamine doesn't recognize, and for one calamine adds before we do.
- **Tests:** one unit test per new row, as `normalize`'s tests already do for every row, and **one
  fixture-level test**: a workbook whose cell holds `#SPILL!` (patch the XML as RFC-035 handoff 05
  did for `t="d"`) reads, and the cell is `CellError::Spill`.
- **RFC-033 §1's mapping table** needs the new rows. That's my amendment, not yours; report the rows.

**3. `XlsxError` is `#[non_exhaustive]` too, with new variants.** `classify_open_error` and
`classify_read_error` compiled, so they have a wildcard. **List every variant 0.39 adds and say which
`OpenErrorKind` or `ReadErrorKind` each lands in.** If a resource-limit error (such as the new
`CellLimitExceeded`) lands in `MalformedSheet`, say so; don't change it. That classification is mine.

**4. The f133 regression must still test what it was written for:** two old sheets claiming the same
new sheet, through `compare_bytes`.
- **Keep the old fixture** as a test that it's now refused cleanly: `MalformedSheet`, no panic.
- **Build a new fixture deliberately** (two sheets with the same name, by patching the XML) that
  opens on 0.39, and move the two assertions to it. **Falsify:** revert the f133 fix in
  `src/matcher.rs` and it must fail.

**5. The `versions` gate, `deny.toml` and the prose:** as at 3.6.1. Change wording, never the site
list. `cargo deny check`: advisories, bans, licenses and sources all ok. Report the licenses of the
four new crates. **The `RUSTSEC-2026-0317` exemption** stays unless the bump changes one of its three
conditions; say whether it did.

**6. The threat model:** record `RUSTSEC-2026-0628`, what it concerns, and the reachability finding,
next to 3.6.1's `zip` record. **One path to check by name:** the `.xlsx` reader enters calamine's OLE
container code (`cfb`) to detect an encrypted workbook (ForskScope's F138 path). Say whether the
advisory's defects are in that code, as far as its text and calamine's 0.39 diff show; if you can't
tell, say that.

**7. The changelog,** under `[3.7.0]` (authorized; dated on the day of the cut, which is the owner's). **The
note carries all of this, plainly:**
- your audit gate goes green; name the advisory id;
- **what we can and can't say about reachability** (§Why), without calling it a fix of a
  vulnerability in this crate;
- **MSRV 1.89;**
- the new `CellError` variants (non-breaking: the enum is `#[non_exhaustive]`);
- **a workbook with a newer error value (`#SPILL!` and others) now opens,** where it failed before;
- **some malformed workbooks calamine used to accept are now refused** (`MalformedSheet`), with the
  f133 fixture as the example;
- the lockfile moves (calamine 0.39 and the four new crates).

## Required tests and checks

- **Totals against 3.6.1's,** default and all features, doctests included. **State whether any golden
  moved.**
- **Both fuzz corpora replayed on the final tree,** on copies, `-runs=0`: `fuzz_open_xlsx_bytes`, and
  `fuzz_self_comparison` with `-a`. A crash stops the unit.
- **`cargo public-api --all-features diff 3.6.1..HEAD`:** exactly the eight new `CellError` variants.
  Anything else stops the unit.
- **Every job in `.github/workflows/ci.yaml`, run locally** where it can be: build and test per
  feature set, `msrv` at 1.89, `fmt`, `clippy -D warnings`, `doc -D warnings`, `deny`, `versions`,
  `package` (`cargo publish --dry-run --locked`).

## Non-change scope

- **Do not commit, tag, push or publish in this repository.** I review the working tree.
- **No RFC-022.** calamine's style API is not this unit.
- **No other dependency** moves by hand.
- `#694`'s four waiting items stay untouched, as at 3.6.1.

## Reply

**ForskScope's channel:** `.git-exclude/review-request/227-sheets-diff-calamine-039.md` in ForskScope,
evidence beside it in `227-evidence/`. **First line: whether any golden moved.** Quote the release note
in full.
