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

## Round 2 (2026-12-06, after reply 227 and review 292)

**Kept as delivered:** the bump, `rust-version = "1.89.0"`, the eight variants, the wildcard arm,
the f133 fixture and its falsification, and `CellLimitExceeded` in `MalformedSheet`. **RFC-033's
error table is amended** (`3d3000e`): read §1 before item 1.

1. **`Other` displays its text unchanged.**
   - `Display` writes `s`, not `#{s}`.
   - The doc comment says it holds the error value exactly as calamine read it, `#` included.
   - **Tests:**
     - a unit test for the display;
     - **a fixture test:** a cell patched to `t="e"` with `#WEIRD!` reads as
       `CellError::Other("#WEIRD!")` and displays `#WEIRD!`.
   - **`tests/diagnostic_codes.rs`:** `Other` leaves the "unreachable shapes" guard. Name the
     test and its doc for the three shapes that remain.
   - **Search `src/`, `docs/` and `tests/`** for any other place that says `Other` can't occur,
     and fix each one.
2. **`RUSTSEC-2026-0543` (chrono, unmaintained): a documented temporary exception**, per RFC-035
   §5.7.
   - **`deny.toml`:** an `ignore` entry whose reason says:
     - informational, unmaintained, no patched version;
     - only the optional `chrono` feature (and `cli`, which enables it) pulls it, with
       `calamine/chrono`;
     - **expires 2027-03-06.**
   - **The threat model:** the assessment and the expiry. **Name what this crate calls in
     `chrono`, and on what input** (a serial read from the file, or a string?).
   - **No replacement of `chrono` in this unit.**
3. **The release note:**
   - **The newly-opening sheets.** Under 3.6.1, a sheet holding `#SPILL!` (or `#GETTING_DATA`,
     `#DATA!`, or any value calamine didn't know) was refused: `ReadSheet`, `MalformedSheet`.
     Now it reads, and an unknown value reads as `CellError::Other`. **Prove it once:** run the
     new `#SPILL!` fixture test against 3.6.1, in a scratch `git worktree` of the clone at
     `e2d9d07`, and quote the error.
   - **Add:** the chrono exception, and its expiry, in one sentence.
   - **Add to *Changed*:** `Other`'s display (it can now occur, and shows the file's text).
   - **Say each thing once.** Lead paragraphs carry what a consumer must act on or will notice.
     *Added* and *Changed* carry the API and the lockfile. Don't repeat one in the other.
4. **f133:**
   - The refusal test asserts exactly `ReadSheet { kind: MalformedSheet, .. }`.
   - `FIXTURE`'s doc comment no longer says the file "still opens".
5. **The threat model:**
   - "ForskScope's F138 path" becomes "the encrypted-workbook check, on every open".
   - "Not reachable … checked rather than assumed" becomes "not called by this crate's code (a
     search of `src/`)".

**Checks:**
- **All of round 1's** again. **`cargo deny check` must now pass in all four parts.**
- The totals against 3.6.1: name every new test.
- **In the reply,** correct the lockfile account (review 292 §4).

**Reply:** `.git-exclude/review-request/227b-sheets-diff-calamine-039.md` in ForskScope. **Quote
the release note in full.** Still nothing committed, tagged, pushed or published here.

## Closed (2026-12-06)

Round 2 accepted. The architect reworded the release note's chrono sentence for consumers, and
removed ForskScope's internal names from the tracked files. **The working tree is the 3.7.0
release candidate.**

**The cut is the owner's:**
1. date the `[3.7.0]` heading;
2. commit;
3. push, and see CI green;
4. tag `3.7.0`, and see the `package` job green;
5. `cargo publish`;
6. the GitHub release, as for 3.6.1.

**Follow-up, not scheduled:** the `RUSTSEC-2026-0543` exception expires 2027-03-06.
