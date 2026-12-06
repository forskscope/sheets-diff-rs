# Changelog

## [Unreleased]

## [3.7.0] - 2026-12-06

**Your `cargo audit` or `cargo deny` gate goes green on `RUSTSEC-2026-0628`.** Calamine before 0.39.0 can be made
to panic or exhaust memory by crafted `.xls`, `.xlsb` and `.ods` files; the defects are in its BIFF, XLSB and ODS
record parsers. **This is a dependency update, not a fix for a vulnerability in `sheets-diff`, and we cannot claim
more than this:** `src/` opens workbooks only through `calamine::Xlsx` — it never calls `Xls::new`, `Xlsb::new`,
`Ods::new` or `open_workbook_auto` — so the record parsers the advisory names are not reachable through this crate,
as far as a grep of `src/` and the advisory's own text can show. The threat model
(`docs/src/maintainers/threat-model.md`) records this next to the 3.6.1 `zip` assessment, including what we can
and can't say about one path this crate's own code does reach: `Xlsx::new`'s encrypted-workbook detection, which
opens the input as an OLE container but never parses a BIFF/XLSB/ODS record.

**MSRV rises to 1.89.0.** Calamine 0.39 requires it; 2.3.0 raised the MSRV in a minor the same way.

**A workbook with an error value calamine didn't recognise now opens, where 3.6.1 refused it.** Under calamine
0.38 (3.6.1's own pin), `#SPILL!` — or any other value calamine's parser didn't know — failed to parse at all,
and the whole sheet came back refused: `ReadSheet { kind: MalformedSheet, .. }`, reported as
`calamine error: Unsupported cell error value '#SPILL!'`. Calamine 0.39 reads it instead: one of eight newly
named kinds (`#SPILL!`, `#CALC!`, `#BLOCKED!`, `#UNKNOWN!`, `#FIELD!`, `#CONNECT!`, `#BUSY!`, `#PYTHON!`) reads
as the matching new `CellError` variant (*Added*, below); anything still unrecognised reads as `CellError::Other`
instead of failing the sheet (*Changed*, below).

**Some malformed workbooks calamine used to accept are now refused.** Calamine 0.39's own changelog says it "may
... now reject a file that it parsed previously"; `tests/f133_claim_each_new_sheet_once.rs`'s original fuzzer-found
fixture is one such file (`ReadSheet { kind: MalformedSheet, .. }`, no panic), and is kept as its own test of that
refusal. The regression it used to carry (two old sheets claiming the same new sheet on self-comparison) moved to
a second, hand-built fixture calamine 0.39 still opens.

**If you enable the `chrono` or `cli` feature, your own gate may report `RUSTSEC-2026-0543` (chrono is
unmaintained; there is no fixed version).** It is a notice, not a vulnerability. Our own `deny.toml` carries a
documented exception for it until 2027-03-06; the threat model records what this crate calls in `chrono`.

### Added

- **`CellError::Spill`, `Calc`, `Blocked`, `Unknown`, `Field`, `Connect`, `Busy` and `Python`**, each displayed the
  way Excel writes it (`#SPILL!`, `#CALC!`, and so on), matching calamine's own `Display` for the corresponding
  `CellErrorType` kind.

### Changed

- **Dependencies:** `calamine` 0.38 → 0.39. New in the lockfile: `cfb` 0.16.0 (MIT), `fnv` 1.0.7 (Apache-2.0/MIT),
  `uuid` 1.29.3 (Apache-2.0 OR MIT), `web-time` 1.1.0 (MIT OR Apache-2.0) — all within this project's existing
  license allowlist, nothing added to it.
- **`rust-version` 1.88.0 → 1.89.0**, and the CI `msrv` job's toolchain pin with it.
- **`CellError::Other` is now reachable, and displays the file's own text.** Its doc comment no longer says
  "cannot occur": it occurs for an error value calamine doesn't recognise, and for a kind calamine adds before
  this crate gives it its own variant. It holds, and displays, the value exactly as calamine read it from the
  file (`#` included) — not with a second `#` prefixed on top.

## [3.6.1] - 2026-11-03

**Your `cargo audit` or `cargo deny` gate goes green, and nothing was exploitable through this crate.** Four RustSec
advisories, `RUSTSEC-2026-0367`, `RUSTSEC-2026-0368`, `RUSTSEC-2026-0369` and `RUSTSEC-2026-0429`, match `zip` 8.6.0,
which this crate's own dependency tree contained, and all four say to upgrade to `zip` 9. If your gate has been red on
3.6.0 and earlier, that is why, and a fail-closed gate firing on them was the right behaviour. **They are not reachable
through this crate.** Every one of them concerns `ZipArchive::extract` or `ZipStreamReader::extract`, which write
archive entries to a filesystem. `sheets-diff` never extracts anything: it reads entries into memory from bytes you hand
it, and `src/` contains no use of either. This is a dependency update, not a fix for a vulnerability in `sheets-diff`.
No behaviour of the crate changes.

**What moves in your lockfile.** `zip` goes to 9 (a single copy now, where there were two), `calamine` to 0.38, and
`quick-xml` to 0.42 on the transitive edge. If you pin or audit any of the three, expect to see all of them change.
`calamine` 0.38 also carries a fix for a Compound File Binary header problem that we contributed upstream; this is the
first release of ours that uses it.

**Why this is a patch.** The public API is unchanged, with nothing added, removed or re-signed, and no reported change,
value or count differs from 3.6.0: the fixture corpus, the goldens and the full suite behave identically on the new
dependencies, and both fuzz corpora replay clean.

### Changed

- **Dependencies:** `calamine` 0.36 → 0.38, the `zip` guard 8.6 → 9, and the dev-only `rust_xlsxwriter` 0.95 → 0.102,
  which is what removes the second `zip` from the tree. The advisory assessment is recorded in
  `docs/src/maintainers/threat-model.md` so it does not have to be redone.

### Documentation

- **`deny.toml`'s duplicate-version note is rewritten to describe the tree as it is**: there is one `zip` and no
  duplicate of any crate, so the `multiple-versions-include-dev` caveat that excused a dev-only `zip` no longer
  describes anything. It was checked, not assumed: with that setting on, the bans check still passes.
- **`docs/src/non-goals.md` was updated where a claim about what `calamine` exposes named the old version, and one of
  those claims no longer held.** The `zip` guard comment in `Cargo.toml` now says it is a guard on `calamine`'s feature
  selection and not a dependency this crate calls.

## [3.6.0] - 2026-10-07

**Nothing to re-check: no reported change, value or count differs from 3.5.0.** This release only adds information beside what was
already reported. That holds by the structure of the code and not only by comparison: both of `compare_formulas`'s early returns come
before the annotation is computed, so the annotation cannot reach the decision to report a change. We also compared the reported set
against 3.5.0 over the whole fixture corpus and a 200-row reproduction, under four alignment modes, and it is identical.

**What is new: `FormulaChange::difference`.** Under `RowKey` or `RowSignature`, a formula that was never edited was reported as
changed, because Excel rewrites row references when rows move: `=C5*2` becomes `=C6*2`. The new field says whether mapping the old
formula's references through the sheet's alignment explains the difference. **Filter out `ExplainedByRowMapping` and that cascade is
gone.** Nothing is suppressed for you: you choose to filter. **`NotDetermined` means we declined, not that the formula is unchanged.**
Stage 1 declines whole classes of formula, and the entry below names them, so a sheet full of them will still show the cascade. Do not
read this release as removing the formula cascade everywhere.

**`RowKey`'s documentation was wrong, and you may have relied on it.** It said the mode "reduces cascades after row insertion/deletion"
without qualification. It removes the cascade of value changes and does not remove the cascade in formula columns. It now says so, and
says what `difference` lets you do about it.

**For maintainers:** a `versions` CI gate now checks that the dependency and MSRV versions our prose names match `Cargo.toml` and
`Cargo.lock`, so a dependency bump cannot quietly make a document false. It checks version strings only.

**Why this is a minor.** The public API only grows: `FormulaDifference`, with four variants, and `FormulaChange::difference`. Nothing
is removed or re-signed, and no reported value changes. `compare_formulas`'s signature changed, and it is not public.

**Where this came from.** ForskScope measured the formula cascade and asked for the capability. They had already checked two things
about its definition that we would otherwise have had to establish: that references must be mapped through the row mapping and not
compared in relative form, and that `$` does not decide whether a reference moves. The rule *never hold a version you could read* is
theirs, and the `versions` gate is that rule applied to our own prose. Thank you.

### Added

- **A formula change now says why its two texts differ: `FormulaChange::difference`, of type `FormulaDifference`.**
  **Nothing is suppressed: the set of reported changes is exactly what it was.** Excel rewrites row references when
  rows move, so under `RowKey` or `RowSignature` a formula that was never edited, such as `=C5*2` becoming `=C6*2`, was
  reported as a change. If you want that cascade gone, filter **out** `ExplainedByRowMapping`. The other values are
  `NotExplainedByRowMapping` (mapped and still different, or a formula added or removed), `NoRowMovement` (no mapping
  attempted: the default `Positional` alignment, or a cell not paired by alignment) and `NotDetermined`.
  **`NotDetermined` means we declined, not that the formula is unchanged.** We decline a formula, whole, if it contains
  a string literal, a sheet qualifier, a structured reference, a whole-column or whole-row form, a defined name, a
  function whose name reads as a cell (`LOG10`), a reference to a row with no counterpart, or a range on a sheet whose
  rows were reordered. Such a formula is still reported as a change, and you will see it unfiltered. See
  `docs/src/migration/v3.5-to-v3.6.md`.

### Changed

- **The JSON output of every formula change gained a `"difference"` string.** It is a string (`"NoRowMovement"` under
  the default `Positional` alignment), where `row_placement` is a tagged object. Nothing is removed or renamed.

### Documentation

- **`AlignmentMode::RowKey`'s documentation no longer claims it "reduces cascades after row insertion/deletion".** It
  removes the cascade of value changes and not the cascade in formula columns. `RowSignature` now points at the same
  note. Excel rewrites the row references, so a formula column over moved rows reports changes nobody made, and
  `FormulaChange::difference` lets a caller filter them out.

## [3.5.0] - 2026-10-06

**Two behaviour changes reach consumers, and both are defect fixes.** First, under `RowKey` or `RowSignature`, a
sheet with a repeated key or signature used to report `Exact` beside the engine's own warning that the pairing may be
a guess. It now reports `Medium`. **If you gate on `confidence == Exact`, such a sheet will now stop passing. That is
the fix, not a regression.** Second, under `RowSignature` a repeated signature now raises a `duplicate_row_signature`
warning (`DiagnosticKind::DuplicateRowSignature`, with `old_count` and `new_count`). If you count diagnostics per
sheet, or treat any warning as a failure, expect one more kind on those sheets. Sheets with distinct signatures get
none.

**The new field and the new route.** `CellDiff` gains `row_placement`, a `RowPlacement` saying which row number each
sheet uses for the change. Under `RowKey` or `RowSignature` one address can carry two distinct changes, each numbered
in a different row space, so a change is identified by its address together with its placement. Collapsing by address
alone merges distinct changes. That is the instruction we published before 3.4.0, and 3.4.0 corrected it.
`CellAddress` now derives `Hash`, so the pair can key a `HashMap`. `DiffView` gains `change_at`, `key_at`,
`first_change`, `position_of`, `next_change` and `previous_change`. A `ChangeKey` identifies a change within one
comparison, not across two. `DiffView::next_after` and `previous_before` are deprecated and keep their behaviour; their
notes say when they can fail to advance. The JSON output gains a `row_placement` key on every cell diff and a
`reasons` list on each alignment summary, which says why a confidence value is what it is.

**Why this is a minor.** The public API is additive throughout, nothing is removed or re-signed, and the deprecations
keep their behaviour (RFC-031 §7). The two behaviour changes correct a value that was reported too confidently, and a
path that stayed silent.

**What the invariant does not cover.** The alignment invariant is checked in debug builds only. The fuzz target that
reaches it, `fuzz_self_comparison`, stays out of CI until `calamine` #694 returns, so it is unfuzzed in CI this cycle.

**Where this came from.** ForskScope asked for the row-space field and were blocked on it for a release. The shape
went through two revisions because they said the first was unusable. The reason value is a set of reasons because a
single value would have hidden the ambiguity veto their gate turns on behind the cause it ignores. The alignment
invariant is theirs: *"you are not short of a mode constructed in a test, you are short of an invariant."* Thank you
to ForskScope for the reports that shaped it.

### Added

- **A change can be walked and identified without anchors.** `DiffView::change_at`, `key_at`, `position_of`,
  `first_change`, `next_change` and `previous_change`, and the `ChangeKey` type. A `ChangeKey` identifies one change
  within one `WorkbookDiff`; it derives `Eq` and `Hash`, so it keys a `HashMap`. Its fields are private, so it is
  produced by `DiffView`. `CellAddress` now derives `Hash` too, so a change's address can key a map. `ChangeAnchor`'s
  documentation now says its `Ord` is not an identity. See `docs/src/migration/v3.4-to-v3.5.md`.

- **Every `CellDiff` now says which row each sheet numbers it in: `CellDiff::row_placement`, of type
  `RowPlacement`.** Under `RowKey` or `RowSignature` one address can carry two entries that are distinct
  changes, each numbered in a different sheet's row space, and `address` alone cannot tell them apart. The
  field can: `PairedByAlignment { old_row, new_row }` for a row alignment paired across the sheets,
  `UnpairedInOldSheet { old_row }` and `UnpairedInNewSheet { new_row }` for a row with no counterpart, and
  `ComparedPositionally { row }` when no alignment ran. A paired row whose old and new numbers differ now
  reports both. Under the default `Positional` alignment every entry is `ComparedPositionally`, and nothing
  else changes. A change is identified by its address together with its `row_placement`, and
  `CellAddress` now derives `Hash`, so that identity can key a `HashMap` as well as a `BTreeMap`. See
  `docs/src/semantics.md`, *Row placement*.

### Changed

- **`RowSignature` now says when a repeated signature has made rows pair by position.** A signature that repeats on
  either side raises a new `DiagnosticKind::DuplicateRowSignature { old_count, new_count }` warning (code
  `duplicate_row_signature`), with the number of repeated signatures on each side. It fires under any
  `sample_columns`, including `None`, because a signature is built from displayed values and not formulas. Consumers
  that count diagnostics per sheet will see one more kind on such sheets. Sheets with distinct signatures get no new
  warning. See `docs/src/migration/v3.4-to-v3.5.md`.

- **A row alignment no longer reports `Exact` for a pairing it cannot vouch for.** A sheet whose rows were paired
  among identical keys (`RowKey`, with a key repeated on either side) or identical signatures (`RowSignature`, with
  a signature repeated on either side) now reports `Medium`, as a keyless or content-placed row already did. Before
  this, `RowKey` with duplicate keys and no keyless row reported `Exact`, and two spurious changes in the README's
  reproduction came with it. Identical duplicates are capped too: the rule keys on the existence of a duplicate, not on
  whether it changes the diff. **If you gate on `confidence == Exact`, a sheet with repeated keys or signatures will
  now stop passing.** `AlignmentSummary` gains `reasons`, which says why a value is what it is, and `is_ambiguous()`,
  which answers the ambiguity question. `confidence` is still not derived from the counts beside it.

- **`DiffView::next_after` and `DiffView::previous_before` are deprecated, and keep their behaviour.** Under `RowKey`
  or `RowSignature` two change rows can share an anchor, and then `next_after` can fail to advance and
  `previous_before` can skip a change. Use `DiffView::next_change` and `previous_change`, which cannot. The deprecation
  notes say so.

- **The JSON output of `CellDiff` gained a `row_placement` key, and it is a tagged object, not a string.**
  Consumers who parse `--format json` or serialise `CellDiff` should expect it. Nothing is removed or renamed,
  and there is no `Deserialize`. Migration notes: `docs/src/migration/v3.4-to-v3.5.md`.

### Documentation

- **RFC-033 §5 is annotated, not rewritten.** Its "one `CellDiff` per logical address" sentence was true only
  under `Positional` alignment; the annotation records what it now means and that the row projection's claim was
  removed in 3.4.0.

## [3.4.0] - 2026-10-06

**One behaviour changed, and it is a defect fix: under `AlignmentMode::RowSignature { sample_columns:
Some(cols) }`, a changed cell could go unreported.** A row with no cell in any sampled column was
silently left out of the comparison, so a real change in that row produced no difference and no
diagnostic, and the sheet's alignment summary said `Exact`. **If you use `RowSignature` with
`sample_columns` set, re-check any result you trusted.** `sample_columns: None` was never affected.
The defect is f130's: the same failure `RowKey` had for keyless rows, fixed there in 3.1.0. It recurred
on the signature path because the two rescues were written separately. Both now share one helper, so
they cannot drift apart unnoticed. Such a row is now paired with an identical row where the two match,
and reported as removed and inserted where it changed; the sheet's confidence is at most `Medium`
whenever this applies; and a new `missing_row_signature` warning gives the count on each side.

**Documentation corrections, which change no behaviour.** The `CellDiff` documentation said one address
carries one entry, and told consumers migrating from a per-facet model to collapse to one row per
address. That holds under `Positional` alignment only. Under `RowKey` or `RowSignature`, collapsing by
address merges distinct changes and loses one. `ChangeAnchor` is a sort position, not an identifier,
and `DiffView::next_after` and `DiffView::previous_before` can fail to advance when two change rows
share one. Both methods now say so. **There is no replacement for them in this release**, and none is
promised here.

**Why a minor.** This release adds public API: `DiagnosticKind::MissingRowSignature`. On this
`#[non_exhaustive]` enum the addition is non-breaking, but it is new surface, so it is a minor release.

**Credit.** ForskScope asked whether `RowSignature` could produce the keyless-row condition, since they
do not use `RowKey`. Reading the code to answer them is what found the dropped change, and their
forty-row case is the shape of the regression test. They also checked and reported that the `view.rs`
navigation defect reaches none of their code, which is why its documentation was corrected here and its
fix deferred.

### Security

- **Fixed: under `AlignmentMode::RowSignature { sample_columns: Some(cols) }`, a changed cell could
  go unreported.** A row with no cell in any sampled column had no entry in the signature map at
  all — not mis-paired, not warned about, simply never looked at — so a real change in that row
  produced zero cell diffs, zero diagnostics, and an `alignment_summary` claiming `Exact`: a
  positive assertion that the pairing was perfect. This is f130's defect (the identical failure on
  `AlignmentMode::RowKey`, fixed in 3.1.0) on the one alignment path f130 did not touch. Such rows are
  now rescued exactly as `RowKey`'s keyless rows already were: rows with identical content on both
  sides pair with one another so an unchanged spacer stays silent, and the rest are reported as
  removed (old side) / inserted (new side), so a changed row reaches the comparison as a whole-row
  change. A new `missing_row_signature` diagnostic (`Warning`) names the count per side, and the
  sheet's alignment confidence is now at most `Medium` whenever this rescue runs — the same `Exact`
  it previously (and wrongly) reported. **Only `sample_columns: Some(...)` is affected; `None` was
  always correct.** If you use `RowSignature` with `sample_columns` set, re-check any result you
  trusted: a sheet this reaches would previously have told you nothing changed when something did.

### Documentation

- **The bug-report template now asks the question this crate most needs answered.** It was GitHub's
  stock default — "Go to '...'", "screenshots", no way to describe a diff defect — so it now asks for
  the exact invocation and `DiffOptions`, the two input workbooks or a minimal reproducing pair, the
  feature combination, and, separately, **whether the crate panicked or returned an `Err`**: the
  no-panic contract is the design goal behind four of this quarter's fixes, so a reporter who answers
  that has done most of the triage. The "Questions / Feedback" contact link pointed at the repository
  the reader was already on; it now points at `docs.rs/sheets-diff`.

- **`Limits::hardened()`'s and `Limits::default()`'s values are now asserted by exact value, not
  just presence.** Their documented consequences — `hardened()`'s boundary table, the threat model's
  per-side row figures, `DEFAULT_MAX_ALIGNMENT_PRODUCT`'s ~0.25 s fill and ~95 MiB table size — are
  arithmetic over those constants, and the only test touching them checked `.is_some()`. Changing a
  value would have silently falsified the documentation. The tests now name what depends on them, so
  the failure says which claim was broken rather than only that something was.

- **A promise we made now fails a build if someone breaks it.** 3.3.0's notes said
  `include_formula_cached_values` does not gate whether cached formula values are compared, and that
  we would not implement its old documented meaning. Nothing in this repository would have failed if
  someone did — the commitment lived in a doc comment, a CHANGELOG entry and a letter. A test now
  asserts that a formula cell whose cached value differs produces the same `CellDiff` with the option
  `true` and `false`, and it fails if the old meaning is implemented. Prompted by a consumer
  observing, about their own equivalent test, that "a commitment in a letter is not a compile error."
  `min_severity`'s "not a resource control" paragraph is also now labelled as advice about mechanism
  rather than a contract, with why no test can pin it: filtering earlier would produce
  byte-identical output and differ only in peak memory, which this crate exposes no measurement of.

- **GitHub's Releases tab said our latest version was 2.3.0.** It was hand-maintained and the habit
  lapsed: `releases/latest` returned `2.3.0` (2026-08-16) while crates.io served `3.3.0`, and sixteen
  tags — every 2.x after 2.3.0, and the whole of 3.x — had no release at all, so the repository's own
  sidebar told a visitor the project last shipped in August and that a major version did not exist. A
  new CI job publishes a release on every tag push, after every gate and after the package-dry-run
  check, with a body **extracted from `CHANGELOG.md`** rather than written by hand — the drift this
  project has spent a week correcting everywhere else. The sixteen missing releases are backfilled
  separately by the project owner, from the same extractor, so they are identical in shape to every
  release this job creates from here on.

- **Documentation corrected: one address does not always carry one `CellDiff`, and `ChangeAnchor` is
  not an identifier.** `CellDiff`'s documentation said one address carries one entry, and told
  consumers migrating from a per-facet model to collapse to one row per address. That holds under
  `Positional` alignment only. Under `RowKey` or `RowSignature` one address can carry two
  `CellDiff`s, each a distinct change numbered in a different row space; collapsing by address
  merges them and loses one. The same false claim appeared in the README and the v1-to-v2 migration
  guide, and is corrected in all three. `output::view::CellChangeRow`'s documentation said it
  follows the same one-row-per-address rule; it has one row per `CellDiff`, and the claim is
  removed. `ChangeAnchor` was documented as a stable identifier for a change row. It is a sort
  position, and under `RowKey` or `RowSignature` two change rows can share one, so
  `DiffView::next_after` and `DiffView::previous_before` can fail to advance. Both methods now say
  so, and the cause is stated first. No behaviour changed; this entry corrects documentation only.

## [3.3.0] - 2026-10-01

**A correctness-and-honesty release: one defect a caller will notice, one piece of our own advice
that cost nothing but looked like it should, and a milestone's worth of making the records and the
checks say what is true.** A plain numeric workbook with **no formulas anywhere** produced one
`Info` diagnostic per numeric cell, **on by default**: measured, a 666 KiB workbook of 20,000 rows
× 10 columns produced 400,000 of them and a 158.9 MiB serialised result, against 1,870 bytes with
the diagnostic's guard working as intended. **The shape changes, not just the count**: a caller
matching on `formula_unavailable` used to get one entry per numeric cell with an `address`; it is
now one entry per sheet per side, `address: None`, with the count in the message — anyone counting
these or reading a per-cell address sees different data after this release. **Separately, if you
set `include_formula_cached_values = false` on our own recommendation — given while that flood was
still unfixed — it cost you nothing: the option never controlled whether cached formula values are
compared, only this diagnostic's gate, and the documentation said otherwise until now.** Found by
ForskScope, reading our code after we gave them that advice. `Limits::hardened()`'s own
documentation is corrected too: it claimed to "comfortably accommodate an ordinary office
workbook," but `max_cells_read` counts populated cells cumulatively **across both sides**, so a
500,000-row, seven-column pair compared against its own revision — an ordinary ledger, not a
hostile file — reads 7,000,014 cells and is refused under this preset; found by M9 unit 06's own
measurement, not assumed.

**One defect stays open, said plainly:** a crafted worksheet panics in builds with debug
assertions on ([calamine#694](https://github.com/tafia/calamine/issues/694)). Release builds
return an ordinary `Err`, but every downstream `cargo test` is a debug build, so this is live
there today.

**This is a minor release, not a patch, despite `cargo public-api` reporting nothing against
3.2.0 at all — simplified or not.** `formula_unavailable`'s shape change is a real behavioural
difference for any caller matching on it, and the `include_formula_cached_values` correction is
advice we published being corrected, not a silent doc tidy — both are reasons a careful reader
needs the version to move, even though no type or signature did.

**And the records.** M9's seven units made the fuzz corpus reach the sheet reader, made the
fixture corpus produce every diagnostic the engine can emit (25 scenarios, up from 19), removed
`src/`'s last two `#[allow(clippy::too_many_arguments)]`, moved five inline test modules to the
project's own stated layout, and corrected six records that disagreed with the code or with each
other — including RFC-035's lifecycle, the handoff-naming convention 21 directories had already
abandoned, and RFC-009's original public `SheetChange` sketch, which differed from the shipped
enum in six ways and had gone unannotated through two earlier units that each read that file
looking for exactly this kind of thing.

### Security

- **Fixed: a plain numeric workbook with no formulas anywhere produced one `Info` diagnostic per
  numeric cell, per side, on by default, with nothing bounding the total — present in every
  released version, back to 2.0.0.** Measured: a 666 KiB workbook of 20,000 rows × 10 columns of
  plain numbers, compared with itself, produced **400,000 `formula_unavailable` diagnostics and a
  158.9 MiB JSON result**, against 1,870 bytes with `include_formula_cached_values` turned off —
  roughly 89,000× the output, from ordinary input, with no formula in the workbook at all. Two
  faults, and the second is why the first was reachable: the diagnostic (`src/diff.rs`) was pushed
  once per numeric cell without an attached formula, with no bound anywhere (`max_diffs_returned`
  bounds diffs, not diagnostics); and its guard, `has_formulas`, was set true on `Ok(None)` from
  the formula-reading pass — **ordinary end of stream, reached by every readable sheet** — so it
  actually meant "the formula pass completed without error," true for essentially every sheet,
  not "this sheet has formulas." The doc comment directly above the loop said what was intended —
  *"don't spam warnings on plain data sheets"* — and did the opposite. **This is the fifth instance
  of the category ForskScope named for us: a marker credited with more than it measured**, and the
  first whose consequence is a resource cost rather than a wrong description. Renamed to
  `sheet_has_formulas`, computed from whether the formula pass actually found and attached a
  formula, so a sheet with none now emits zero. Measured the genuine case before deciding the
  shape: a realistic 1,000-row sheet mixing formula and plain-numeric columns would have produced
  8,000 of these per side under the old per-cell scheme (6.6 MB of JSON for one sheet) — excessive
  even when the case is real. `formula_unavailable` now fires **once per sheet per side**, with the
  count in its message (`address: None`, since it is no longer about one cell), not once per cell;
  a genuinely formula-bearing sheet still reports it, unchanged in kind. No public API change: the
  count is text, not a new field, since adding one to `DiagnosticKind::FormulaUnavailable` — a
  currently-unit variant — would itself be a breaking change under `#[non_exhaustive]`, and this
  defect fix is not the place for that.

### Changed

- **`include_formula_cached_values` never controlled whether cached formula values are compared, and
  its documentation said it did.** The field is read in exactly one place that affects behaviour —
  the `Info` diagnostic gate above — and a formula cell's cached value is compared as an ordinary
  value whatever this option is set to. Verified: a cell with identical formula text on both sides
  and a differing cached value produces the same `CellDiff` either way. **If you set this `false`,
  including on our recommendation while the diagnostic flood above was unfixed, you did not lose any
  comparison.** The doc comment now says what the option does. The option's *name* remains
  misleading, which is a v4 question rather than something to change under a minor; it is also now
  largely redundant, since `min_severity` suppresses the same one diagnostic per sheet. Found by
  ForskScope, reading the code after we told them the workaround would cost them cached values.

- **`formula_unavailable` changes shape: once per sheet per side carrying a count, not once per
  numeric cell.** A caller counting these, asserting on their number, or reading per-cell
  `location.address` from one will see a different result: at most two per sheet now (one per
  side), each with `address: None` and the count in `message`, instead of up to one per numeric
  cell with an address. The severity, `DiagnosticKind`, and the condition that raises it
  (a numeric cell with no attached formula, on a sheet that genuinely has at least one formula) are
  unchanged; only the volume and shape are. See *Security* above.

### Documentation

- **Two descriptions of `formula_unavailable` corrected before this release went out.**
  `docs/src/semantics.md` walked a reader through the old per-cell shape — "five `Info`
  diagnostics… the other four are `formula_unavailable`… one per numeric cell" — on the very fixture
  whose golden the fix moved, and `src/output/text.rs`'s `DISPLAY_THRESHOLD` doc comment described
  the same diagnostic in the present tense as "pushed per numeric cell". The `assert_eq!` on that
  documentation page *was* corrected when the defect was fixed, and the sentence beneath it was not,
  so a compiled assertion and the prose explaining it disagreed for one release cycle. The page now
  records that, where it happened.

- **The fixture corpus now produces every diagnostic the engine can emit.** Seven codes had no
  scenario asserting them; two of those were "covered" only by accident, on sheets that could not
  legitimately produce them. Scenarios 12–17 close all seven, each asserting the diagnostic's
  payload rather than its code string, and RFC-036 §5.4 now carries the obligation it had never
  stated — with an explicit allowance for deferring a code by name and reason, which went unused.
  Also corrected: RFC-009 §5's proposed public `SheetChange` model, which differs from the shipped
  enum in six ways and had survived two earlier units that both read that file.

- **Internal layout now follows the project's own Rust rule, and two `#[allow]`s are gone.** Five
  modules' inline `#[cfg(test)] mod tests` blocks moved to `src/<module>/tests.rs`, and
  `src/output/mod.rs` became `src/output.rs` in the 2018 style. No test changed: the sorted test-name
  inventory is identical before and after under all five feature combinations. `build_sheet_diff`
  took eleven arguments behind `#[allow(clippy::too_many_arguments)]`; six of them were two
  `(CellMap, Option<(u32,u32)>, Option<(u32,u32)>)` triples, which is exactly the `SheetReadResult`
  alias `read_sheet_cells` already returns, so it now takes two and the function body is unchanged.
  The second `#[allow]`, on a seven-argument function, turned out to be dead — clippy's threshold is
  *more than* seven. `src/` now carries no `#[allow]` at all, which is what CI's lint comment has
  always claimed. No public API change.

- **RFC-035 moved to `done/` and the handoff-directory naming rule rewritten to describe what the
  project does.** RFC-035's own Status field was the only signal still calling it unshipped; every
  other reference said 2.3.0. Moving it broke six live links, now fixed. And `rfcs/README.md`
  required handoff directories to be named `NNN-slug/` while **21** of them are not — each already
  explaining its own departure in its own README. The rule now names the forms in use, says the list
  is not closed, and states the actual requirement: a directory that is not `NNN-slug/` says why in
  its README. RFC-036 stays in `accepted/` deliberately, since §5.4 gained a normative sentence this
  week, and RFC-037 — absent from the index entirely rather than misdescribed — now has a row.

- **Six records corrected against the code and against each other (M9 unit 03); none change
  behaviour.** `fuzz/README.md` said CI "does not run" the fuzz targets directly beneath the
  paragraph that had just explained `fuzz-smoke` running all four, at `-runs=0`/`-runs=20000` —
  now says so. `performance.md`'s "~450 bytes/cell" is dated and re-checked: re-measuring on the
  current tree gives 427–431 B/cell and a 2.7–4.9% `compare_bytes` overhead (was committed as
  442–448 B/cell, 2.6–4.8%) — same conclusion, drifted by single-digit percent, as expected of an
  unguarded point-in-time figure. `README.md` said `calamine` 0.36 is "pinned"; `Cargo.toml`
  carries the ordinary caret range and nothing relies on an automatic patch bump, so it now says
  "0.36.x, resolved by the lockfile." RFC-013 §5's exit-code table named codes 4 and 5; `src/main.rs`
  has never emitted either — everything maps to 0/1/2/3, matching the CLI's own `--help` text —
  annotated as the original proposal, not the shipped contract. A dead `let _ = confidence;` binding
  (`src/matcher.rs`) and a doc comment repeating one line of itself (`src/lib.rs`) are gone; `git
  diff src/` has no behavioural change. The bug report template asked how the user "started the
  server" — this crate has none — now asks how `sheets-diff` was invoked. Two more items from the
  same audit were already fixed before this unit started (a dead binding in `src/matcher.rs` f133
  removed, and a doubled position fetch in `src/diff.rs` that the streaming-read rewrite already
  eliminated) and needed no change. RFC lifecycle questions for RFC-035/036/037 and the eighteen
  handoff directories that don't match `NNN-slug/` are reported, not resolved, in this unit's review
  request — both are rulings for the architect, not a documentation fix.

## [3.2.0] - 2026-09-29

**Security and correctness release. Two of the three fixed defects were present in shipped
versions, not just unreleased work — that is the fact to lead with.** A 512-byte file could abort
the process with a 9.26 GB allocation, present in every released version; **a caller's own
mitigation did not help** — `max_input_bytes` cannot see it (the file is 512 bytes) and
`Limits::hardened()` did not prevent it either, verified. Under `SheetMatchingMode::ExactNameThenIndex`,
a sheet could vanish from `WorkbookDiff::sheets` entirely — not `Removed`, not `Added`, absent, with
no diagnostic — and one of the two shapes that reaches it shipped in 3.1.0 and every earlier release
carrying that mode; the other shape is new, introduced only by this release's own fix to a third,
related defect (two old sheets sharing a name could make a third sheet's real content read as
spurious changes), which was unreleased work only. **One defect stays open and is said here
plainly, not left for a reader to discover:** a crafted worksheet panics in builds with debug
assertions on (`calamine` [#694](https://github.com/tafia/calamine/issues/694)) — release builds
return an ordinary `Err`, but every downstream `cargo test` is a debug build, so this is live there
today. Separately, row alignment (`RowKey`/`RowSignature`) is now cancellable — a cancel requested
during alignment used to run to completion regardless, taking as long as 23.6 s to be observed; it
is now observed in single-digit milliseconds — and the pass that builds the set of cells to compare
after alignment is now linear instead of quadratic in the sheet, with no ceiling in `Limits` before
this release (37 s → 154 ms on one row compared against 40,000).

**This is a minor release, not a patch, despite `cargo public-api` showing no difference at all
against 3.1.0.** A comparison cancelled during alignment now returns
`Err(SheetsDiffError::Cancelled)` where it used to run to completion and return `Ok` — a real
behaviour change a caller relying on cancellation will notice, even though no type or signature
moved. A caller will also notice: sheet matching now reports a `Removed` sheet where it used to
report a bogus `Moved` one, or nothing at all; and aligned comparisons of asymmetric workbooks are
dramatically faster.

**Where these came from.** The alignment work below was found by ForskScope, who reported it by
measuring each alignment mode's *failure* cases rather than its successes — the same pattern behind
3.1.0. The three correctness fixes below came from our own fuzz corpus reaching the sheet reader for
the first time this cycle; the third of them was found by the dev team while testing the
neighbourhood of its own fix to the second, rather than left for a later audit to rediscover. That
is how we would like the next ones to arrive, from either source.

### Security

- **Fixed: a 512-byte file caused a 9.26 GB allocation and aborted the process — present in every
  released version through 3.1.0.** Opening a workbook parsed it as a CFB (OLE2) container before
  anything else, and a header field reached `Vec::with_capacity` unchecked against the file's actual
  size (`calamine` 0.36.1, `xlsx/mod.rs:2939` → `cfb.rs:260`). `max_input_bytes` could not help — 512
  bytes passes it, the allocation size comes from a field *inside* the input, not its length — and
  **`Limits::hardened()` did not prevent it either.** The abort was not an `Err` a caller could catch.
  A `.xlsx` is a ZIP archive; `src/open.rs` now declines anything that does not begin with the ZIP
  magic *before* handing it to the parser, with a byte-scan carve-out (never a parse) for a real
  encrypted `.xlsx`, which is a CFB container by design — `EncryptedWorkbook` is unchanged for real
  encrypted workbooks. No public API change. The minimized crash input now returns an ordinary
  `Err`; committed as `tests/fixtures/f132/oom-artifact-515b.bin` and asserted in
  `tests/f132_decline_before_delegating.rs`. Tracked upstream as
  [calamine#714](https://github.com/tafia/calamine/issues/714), open since 2026-08-31 and reported
  there independently of us; this fix does not wait on it, because declining non-ZIP input makes the
  CFB parser unreachable rather than merely bounding it.

- **Fixed: two old sheets sharing a name could make a third sheet's real content vanish and reappear
  as spurious changes — ours, not a dependency's.** `src/matcher.rs`'s exact-name phase paired each
  old sheet with the *first* new sheet of the same name, without checking whether that new sheet was
  already claimed by an earlier old sheet: two old sheets with one name both matched the same new
  sheet, and the genuine second new sheet of that name was silently reported `Added`, with its
  (actually identical, on self-comparison) content read as spurious changes. **This one did not crash — it was a silent
  wrong answer**, the category
  this project treats as worse than a visible failure. Found by `fuzz_self_comparison`'s oracle (zero
  cell diffs on a workbook compared with itself), validating the fix above; reproduces
  deterministically outside the fuzzer. **The later matching phases were checked and do not repeat
  this pattern** (`index_match`'s own claim-tracking is correct) — though fixing this exposed a
  related, distinct defect in `ExactNameThenIndex` mode's post-processing, fixed separately below.
  Reachable only through a workbook reporting duplicate sheet names, which Excel's UI will not
  produce but a file we did not write is not obliged to avoid. No public API change. Committed as
  `tests/fixtures/f133/self-compare-duplicate-names.bin` and asserted in
  `tests/f133_claim_each_new_sheet_once.rs`.

- **Fixed: under `ExactNameThenIndex`, a leftover sheet whose name happened to match an unrelated,
  already-matched pair's name vanished from the result entirely — not `Removed`, not `Added`,
  absent, with `WorkbookDiff::sheets` one entry short and no diagnostic.** **Present in released
  versions, including 3.1.0** — verified at the tag. Two shapes reach it, and they have different
  histories. A duplicated **new** sheet (one old `X`, two new `X`) lost the second one in 3.1.0 and
  every earlier release carrying this mode; nothing masked it. A duplicated **old** sheet reached it
  only after the fix above stopped one old sheet from double-claiming another's match and so let a
  genuinely-unmatched leftover through — so that half is new, and unreleased. In both, the "still
  unmatched" filters asked whether *any* matched pair shared the candidate's **name**, not whether it
  *was* the candidate, so a name collision with an unrelated pair hid it. `src/matcher.rs` now compares `SheetRef::index`
  (the sheet's position within its own workbook, assigned once via `.enumerate()` in `src/open.rs`
  and therefore unique within each side) instead of `name` in both filters. **The worse of the two
  defects in this area**: the previous one produced a wrong classification for a sheet that was still
  present in the result; this one made a sheet disappear with nothing for a caller to detect. All
  three `SheetMatchingMode`s now agree on the sheet *set* for the same input, differing only in how
  an unmatched pair is classified. No public API change.

- **Known, unfixed: a crafted worksheet panics in builds with debug assertions on** — an unbounded
  base-26 column-letter multiply in `calamine` (`xlsx/mod.rs:2838`). Release builds wrap and return
  `Err(sheet is malformed)` on the artifact in hand; every downstream `cargo test` is a debug build,
  so it is live there. Tracked upstream as
  [calamine#694](https://github.com/tafia/calamine/issues/694), open since 2026-07-26. Our pre-screen
  cannot reach it — it lives inside a valid archive. Not introduced by this release; unreachable by
  any fuzz target before this month's fuzzing work. `fuzz_self_comparison` stays out of CI's
  `fuzz-smoke` matrix and `fuzz/corpus/fuzz_open_xlsx_bytes/paired_encrypted` stays quarantined until
  it closes — not because either seed is wrong, but because restoring them to *active* fuzzing
  measurably raises how often CI hits it within its own run budget (0/20 → 3/20, one example; see
  `fuzz/corpus-quarantine/README.md`). Both seed and target are still committed and still exercised
  in-process by the ordinary test gate.

### Changed

- **Row alignment is now cancellable.** A `Cancellation` was polled while reading and while comparing, and not at all while
  aligning, so under `AlignmentMode::RowKey` or `RowSignature` a cancel requested during alignment was not observed until it
  ended: reproduced as 1.2 s after the request on 4,900 rows × 3 columns (the comparison ran to completion and returned
  `Ok`), 3.9 s on 4,900 × 12, 23.6 s on 4,900 × 24. It is now observed in **4.6 ms, 5.8 ms and 11.6 ms** respectively.
  Alignment polls once per row of the LCS table, and once per row in each of the three loops that build the set of cells to
  compare — which, when measured, **were most of an aligned comparison's time on a wide sheet, not the LCS table** (0.99 s against
  0.25 s at 3 columns; 29.8 s against 0.25 s at 24; see *Fixed*, which made them cheap). **The behaviour change:** a comparison that used to run to completion
  after a cancel now returns `Err(SheetsDiffError::Cancelled)`. No public API changed, and a comparison that is not cancelled
  returns exactly what it did (checked field for field, in all three alignment modes).

### Fixed

- **Under any alignment mode, building the set of cells to compare no longer takes time quadratic in the sheet — and nothing
  in `Limits` had bounded it.** After alignment, each matched, removed and inserted row's cells were found by scanning the whole
  cell map (`keys().filter(..)`), once per row: O(rows × cells). **`max_alignment_product` never covered it** — it bounds
  `old_rows × new_rows`, the LCS table — so an *asymmetric* pair passed it: a one-row sheet against a 40,000-row one (a product
  of 40,000, against a default bound of 25,000,000) took **37 s** under `RowKey` where `Positional` took 0.13 s, and a sheet may
  have 1,048,576 rows. `RowSignature` paid the same cost; it was not specific to keyed alignment. On a wide sheet it was most of an
  aligned comparison (4,900 rows × 24 columns: 25 s of 25.2 s). Each row is now read with a range query on the ordered map, so the
  set is built in O(cells): the same one-against-40,000 pair takes **154 ms**, 4,900 × 24 takes **0.48 s**. **Results are identical**
  — all 19 corpus scenarios × 4 alignment modes and 360 generated pairs × 3 modes, the full result hashed before and after.
  No `Limits` field was added: making the cost linear is the fix, and a bound on a cost that can be removed would have been a
  worse answer. Present in every release with row alignment, 2.1.0 through 3.1.0.
- **`tests/alignment_cancellation.rs` asserts on poll counts only; its four elapsed-time ratios are gone.** Each bounded the
  cancelled run as a fraction of the same comparison run to completion — a proxy for "the cancel was observed in this phase"
  that holds only while that phase dominates the run. It stopped holding twice at once: the fix above made the coordinate loops
  cheap, and the fill's ratio, on a larger fixture, ended up measuring the allocate-and-zero of a 256 MB LCS table shared by
  both runs. An aligned run of a fully-matching pair now polls `positional_polls + rows + rows` exactly, so removing any one
  poll leaves a count short by the row count — which fails four tests instead of one, on any machine. No library code changed.

### Documentation

- **The fuzz corpus reaches the sheet reader.** `fuzz_open_xlsx_bytes` split its input at
  `data.len() / 2`, so a seed had to be two workbooks concatenated and of exactly equal length;
  every seed in the corpus failed at `not an xlsx file`, and no code past the ZIP-header check had
  ever been fuzzed. The framing is now a length prefix, and a second target,
  `fuzz_self_comparison`, compares a workbook with itself under a fuzz-driven `AlignmentMode` and
  bounded `Limits` — an oracle (zero cell diffs, every alignment mode), not "did not panic" —
  reaching read, normalise, match, align and compare on every input. `tests/` gained the permanent
  guard: at least one seed per corpus must reach the reader, checked in the ordinary gate. No
  library code changed by that unit. **Reaching the reader immediately found three defects, and a
  fourth was found while fixing the third. Three are fixed in this release; one remains open — the
  `calamine` overflow. See *Security* above.**

- **`docs/src/maintainers/performance.md`** records where an aligned comparison's time goes and what now polls, and settles
  a hedged claim: the "23×-inflated, clearly-wrong delta" an earlier measurement discarded was the real one (the LCS table),
  reproduced on the tree before the clone was deleted. It also records the cost of building the compared-cell set, before and after
  the fix under *Fixed*, and the corrected phase table. `benches/memory.rs` was measuring an alignment that did not happen
  (`columns: vec![0]`, but key columns are 1-based); it now keys the id column and asserts the alignment ran.
- **A published figure corrected: `max_alignment_product`'s worst case is about 0.25 s, not "~15 ms".** The doc comment on
  `DEFAULT_MAX_ALIGNMENT_PRODUCT`, the README and the threat model all said the default bound kept alignment's worst case
  "under ~15ms". That number came from a measurement of the LCS table's **allocation** (plus a touch of 2,000 of its 5,001
  rows); **filling** the table at the bound takes about 0.25 s — 17× more — measured at 4,900×4,900. The three sites now say
  which phase they measure and give the fill's cost, and the fill is cancellable as of this release. The memory figure was
  correct and had lost its unit: 100,040,004 bytes is ~95 MiB. **The bound's value is unchanged and still justified** — 0.25 s
  at the bound against ~9.5 GB two size classes above it is the same curve that chose 25,000,000.

## [3.1.0] - 2026-09-26

**Minor release: a row with a blank key was never compared. Under `AlignmentMode::RowKey`, a row with
no cell in the key column — a subtotal, a spacer, a note — was left out of alignment and then
skipped by the comparison, so a change in it was reported as no change, and the alignment summary
said `confidence: Exact` about rows it had not looked at.** It was present in **twelve releases,
2.1.0 through 3.0.0**, established by running the same comparison against each tag's own source.
`Positional` and `RowSignature` never had it.

ForskScope reported it, by measuring each alignment mode's *failure* cases rather than its success
cases: 2,000 rows with a unique ID blank in about 5% of them. That is how we would like the next one
to arrive.

**It is a minor and not a patch** because the fix needs a new `DiagnosticKind::MissingAlignmentKey`
(the `missing_alignment_key` warning), and `DiagnosticKind::code()` documents that new variants
arrive in a minor release. Nothing was removed or changed; the public API only gains that variant.

**The behaviour you will notice: `RowKey` now reports more.** Keyless rows that are identical on both
sides are paired and silent. A keyless row that *changed* appears as a removal plus an insertion —
more than `Positional`'s single changed cell, and deliberate until pairing a changed row with its
counterpart has a design. And `confidence` is capped at `Medium` whenever any row was keyless,
including when every keyless row paired. A sheet whose rows all have a key gets the same result,
byte for byte, as in 3.0.0.

### Added

- **`DiagnosticKind::MissingAlignmentKey { old_count, new_count }` and its code `missing_alignment_key`**, raised
  by `AlignmentMode::RowKey` when rows have no cell in any key column (see *Fixed*). A new variant of a
  `#[non_exhaustive]` enum and a new row in the `code()` table: additive, and the reason this is a minor release.

### Fixed

- **`AlignmentMode::RowKey` no longer drops rows that have no key: a change in such a row was
  reported as no change, under an alignment summary that said `Exact`.** A row with no cell in any
  key column — a subtotal line, a spacer, a note — was excluded from alignment and then never
  compared: it was in none of the matched, removed or inserted rows, so its cells reached no
  comparison, `cell_diffs` said nothing, and `alignment_summary` reported `confidence: Exact`
  with no diagnostic. Four rows, one with a blank key and one cell changed in it: `Positional`
  reports the change, `RowKey` on that column reported none. **Every release from 2.1.0, which
  introduced `RowKey`, through 3.0.0 is affected** — twelve releases, established by running the
  same comparison against each tag's own source; 2.0.x has no `RowKey`. (`AlignmentMode::HeaderColumn`,
  removed in 3.0.0, was `RowKey` on column 1 and had the same defect.) It was reported by ForskScope,
  who measured the alignment modes' failure cases: 2,000 rows with a unique ID blank in about 5% of
  them matched 1,901 rows and silently omitted the rest.
  **Now, under `RowKey`:**
  - **A row with no cell in any key column is never absent.** Rows with the same values in the same
    columns on both sides are **paired with one another**, in row order, and compared like any other
    matched pair — an unchanged subtotal or spacer line is silent. The rest are **unmatched**: removed
    (old side) or inserted (new side), so a change in a keyless row reaches the comparison as a
    whole-row change, and the alignment summary's `removed_rows` / `inserted_rows` count it. A key
    column that no row populates, or an empty `columns` list — which compared nothing at all before —
    is the same rule applied to every row. On the reporter's shape (2,000 rows, 12 columns, a blank ID
    in every twentieth row, one cell changed in a blank-key row) `Positional` reports 1 cell diff and
    `RowKey` now reports 22, all in the changed row; a first version of this fix, which reported every
    keyless row as removed and inserted, reported 2,200. A workbook compared with itself reports none.
  - **A `Warning`, `missing_alignment_key`** (`DiagnosticKind::MissingAlignmentKey { old_count,
    new_count }`), on the sheet, names how many rows each side had without a key, and is raised
    whenever there is one, however few and however many of them paired.
  - **`confidence` is at most `Medium` when any row had no key**, never `Exact` and never `High`: a
    row placed by its content, or not at all, is not one placed by a key.
  **What is not done.** A keyless row that *changed* is not paired with its counterpart: it is
  reported as a removal plus an insertion, which is more than `Positional`'s single changed cell.
  Pairing it needs a design (which neighbour; what happens when the counts differ between sides) and
  is a separate change. Rows that have *some* of several key columns are keyed by the values they
  have, as before. `Positional` and `RowSignature`, and what `RowKey` does with rows that have a key,
  are unchanged; a sheet whose rows are all keyed gets the same result, byte for byte, as in 3.0.0.

## [3.0.0] - 2026-09-26

**Major release: a correction, not new capability. 3.0.0 removes and renames API that
described behaviour the engine does not have, and adds nothing except two builder setters that
close gaps.** A caller upgrading gets no new feature; they get an API that stops claiming things
that were never true. Every defect in it was found by us, in readiness reviews and while scoping
the work; no user reported any of them.

**Two changes need action from every caller they affect.**

1. **The options structs are `#[non_exhaustive]`, so struct-literal construction no longer
   compiles — including `..Default::default()`.** This is the pattern our own API guide showed
   (`Limits { max_sheets: Some(50), ..Limits::default() }`) and a test pinned as a compatibility
   promise, so anyone who followed the guide is affected. Use the builder, or `Default::default()`
   and assign the fields. `CellAddress` and `ComparedRange` are marked the same way.
2. **`to_json` and `to_json_pretty` return `String`, not a `Result`.** Delete the `?` or
   `.unwrap()`.

**What the break buys.** You pay once; in exchange, every option added after 3.0.0 — including the
return of one of those removed here — is an added field and not a breaking change.

**The rest are removals**, nine of them, of values nothing produced, options that could only
fail, and names that duplicated another. Each has a row in the
2.6.0 → 3.0 migration guide (`docs/src/migration/v2-to-v3.md`), which also says what did not change:
which cells differ and which sheets pair, the six `compare_*` entry points, and the CLI's exit codes
are as they were. Some changes do not stop your code compiling, so they need a look if you match on
diagnostic code strings, consume `--format json` or parse the CLI's summary line: the four removed
code strings simply stop matching; in the JSON the `reason` string on a rename, the `errors` count,
`location` on some diagnostics and `metrics.cells_read` on some results change; and the summary
line loses its `N error(s)` half.

### Added

- **`DiffOptionsBuilder::date_compare_policy` and `DiffOptionsBuilder::max_cells_read`, so the
  builder covers every option.** `DiffOptions` documents `builder()` as the way to configure it,
  and two of its leaf options had no method there: `comparison.value.date`
  (`DateComparePolicy`, a real option with real behaviour) and `limits.max_cells_read`, whose five
  `Limits` siblings each had one and which could only be set by rebuilding the whole `Limits`.
  `max_cells_read` takes an `Option<u64>`, as `max_alignment_product` and `max_input_bytes` do, so
  `None` can be said. **`DiffOptions`'s documentation no longer needs an "except"**, and
  `src/builder_coverage.rs` now enforces it: it sets every leaf through the builder, checks that each
  setter changes its own leaf and no other, and stops compiling if an option is added without being
  listed. Field assignment still works; no option's type, default or behaviour changed.

### Changed

- **`SheetMatchReason` now says what the matcher did — breaking.** Every rename this
  crate reported carried `SheetMatchReason::IndexAndContent`, which asserts that cell
  content was compared. No cell content is ever compared: the matcher considers sheet
  names, tab positions, and which sheets are left over. The one value that was ever
  produced was wrong at all three sites that produced it, and at one of them
  (`RenamedAndMoved`, two sheets that were paired only because each was the last
  unmatched one on its side) neither half of the name was true. The enum is now
  `SheetMatchReason { SameIndex, SoleRemainingPair }`:
  - **`SameIndex`** — the two sheets sit at the same tab position and were paired on that
    (under the default mode they were also the only unmatched sheet on each side).
  - **`SoleRemainingPair`** — the names and the positions both differ, and the pair was
    formed by elimination: each was the only unmatched sheet left. The weakest pairing the
    matcher makes, and now distinguishable from the other.

  **What a caller writes instead.** `IndexAndContent` was produced for *every* rename, so
  an arm on it meant "this is a rename": match `SheetChange::Renamed { .. }` /
  `RenamedAndMoved { .. }` for that, and use `reason` only when you want to weigh how far to
  trust the pairing. Code that did `SheetMatchReason::IndexAndContent => …` no longer
  compiles, which is the intended signal; a wildcard arm would have kept acting on a false
  premise. **Serialised output changes:** `"reason": "IndexAndContent"` becomes
  `"reason": "SameIndex"` (same index, in either matching mode) or
  `"reason": "SoleRemainingPair"`. `--format json` shipped in 2.6.0, so this string is a
  machine-readable surface. **Matching itself is unchanged** — which sheets pair with which,
  as which `SheetChange`, at which `confidence`: 22 sheets in the 19 corpus scenarios,
  identical to 2.6.0 apart from that one field, and the same for the synthetic
  rename cases in every matching mode.

- **`DiagnosticLocation` now says which sheet a sheet-level diagnostic is about — a change to serialised
  output.** `--format json` shipped in 2.6.0, so `location` is a published, machine-readable field, and
  it was half-populated: of eleven places that build one, two set both `sheet_order` and `sheet_name`, one
  set only the name, and eight set neither — including the two warnings whose job is to say the diff may
  be wrong, `alignment_bound_exceeded` and `duplicate_alignment_key`, which the engine puts inside a specific
  sheet's `diagnostics` and then recorded no sheet for. A consumer could not tell "this is not about a
  sheet" from "nobody set this". **Now, in the JSON:**
  - `alignment_bound_exceeded` and `duplicate_alignment_key`: `location.sheet_order` and
    `location.sheet_name` go from `null` to the sheet's position and name. For a renamed or moved sheet
    that is the **new** workbook's sheet (the label the text renderer uses); for a sheet that exists only on
    the old side, the old one.
  - the sheet-visibility diagnostic (`unsupported_workbook_metadata`, category
    `sheet_visibility_changed:…`): `location.sheet_order` goes from `null` to the sheet's position in the new
    workbook. It used to set the name without the order.
  - **Everything else is unchanged, deliberately:** a diagnostic that is not about a particular sheet — a
    defined-name change, the blanket coverage note, an ambiguous rename (which concerns several candidates) —
    keeps `null` for both, and that now *means* "not about a sheet". `DiagnosticLocation`'s documentation
    states the rule: the two fields are set together or not at all.
  No type changed, so a Rust caller still compiles, and no diagnostic was added, removed or re-classified:
  per-scenario diagnostic counts are identical to 2.6.0 across the corpus and every synthetic case. The
  text output is unchanged too (`render_unified` already named the sheet from the owning `SheetDiff`).

- **`DiffMetrics::cells_read` and `Limits::max_cells_read` now count populated cells, not the area of their
  bounding box — a change to a published metric and to what a security preset accepts.** The two are one
  number (one accumulator in `src/diff.rs`), so they change together. Through 2.6.0 it was the area of
  the bounding box of each sheet's populated cells, summed over sheets and sides: the memory a *dense*
  read allocated, until 2.5.1 made the read stream and nothing spent it any more. The name said cells and
  the number was geometry — `sparse_range` (two populated cells, `A1` and `Z100`) reported **5,200**
  against `cells_compared`'s **2**; it now reports **4** (two cells on each of two sides). A styled blank
  cell is still not counted, and a repeated address counts once, so the figure is the size of the cell maps.
  - **The metric.** `--format json` publishes it, so it is a machine-readable surface: `metrics.cells_read`
    reports a different number wherever a sheet's box has empty positions inside it. On the corpus that is
    **3 of 19 scenarios** — `sparse_range` 5200 → 4, `chart_sheet` 8 → 6, `formula_shifted_origin` 6 → 4 —
    and the other sixteen are unchanged, because their boxes are full. No type changed, so a Rust caller
    still compiles; anyone who stored or asserted on the number sees the change. `cells_read >= cells_compared`
    still holds (checked, not assumed).
  - **The limit, and `Limits::hardened()`.** `max_cells_read` now fires on the running count of populated
    cells retained, before each cell is retained — still before the memory it bounds is spent, and still
    mid-sheet. `LimitExceeded { limit: CellsRead, observed }` reports the running count at the breaking cell,
    so `observed` is `max + 1`, not the running box area (2.5.1 through 2.6.0). **What it accepts changes in
    one direction only.** A bounding box contains every cell in it, so the populated count never exceeds
    the box area: a workbook the new bound refuses, the old one refused too. **Nothing that was accepted is
    newly refused; some that were refused are now accepted.** The case that moves is the one that motivated
    the streaming read: a few kilobytes, two populated cells, a 20-million-position box. It was refused by a
    bound of 1,000 and by `hardened()` (5,000,000); **it is no longer refused by either**, because it costs
    memory in proportion to its two cells — measured at about 0.13 MB under `hardened()` against a 64 MiB
    budget, where the dense read cost about 646 MB. A workbook with many populated cells in a small box is
    refused exactly as before. `hardened()`'s value, 5,000,000, is unchanged; whether it is still the right
    number is a separate question. The threat model's *Sheet reading* section records all of this.

- **The options structs are `#[non_exhaustive]`: one break now, in exchange for every future option being additive.**
  Every *top-level* result struct was already `#[non_exhaustive]` (`WorkbookDiff`, `SheetDiff`, `CellDiff`,
  `DiffSummary`, `DiffMetrics`, `Diagnostic`, `DiagnosticLocation`, `SheetRef`) — though not every type
  reachable from one, which is why `CellAddress` and `ComparedRange` are marked below; the *options* structs — `DiffOptions`,
  `ComparisonOptions`, `ValueCompareOptions`, `MatchingOptions`, `Limits`, `ExecutionOptions`, `DiagnosticOptions`,
  `OutputOptions` — were not, so a caller could write a struct literal naming every field and **any new option broke
  that code**. That was an oversight, not a decision, and it could only be fixed at a major. **After this, adding an option
  to any of them is an added field and not a breaking change**, and so is bringing back one of the options 3.0.0 removed
  (RFC-022's format comparison, a formula normaliser, column alignment). You pay once, here. Fields stay `pub`: reading and
  assigning them from your own code works exactly as before — only *constructing* by struct expression is rejected.
  **Migration.** A struct literal, or struct-update syntax, no longer compiles:
  ```rust
  // 2.x — does not compile in 3.0 (error[E0639]: cannot create non-exhaustive struct using struct expression)
  let limits = Limits { max_sheets: Some(50), ..Limits::default() };
  ```
  Use the builder, which covers every option, or `Default` followed by assignment:
  ```rust
  let opts = DiffOptions::builder().max_sheets(50).build()?;          // preferred
  let mut limits = Limits::default();                                  // or: Default, then assign
  limits.max_sheets = Some(50);
  ```
  **`..Default::default()` is not a substitute** — functional update is itself a struct expression, and is rejected from
  outside the crate exactly as a full literal is. This applies to all eight structs, and to `Limits { .. }` in particular,
  which the API guide used to show. The same change is why `ComparisonOptions { .. }` construction had to break in this
  release anyway (see the format-option removal). Inside your own code nothing else changes: `Default`, every field, every
  setter and the builder are as they were.

- **`to_json` and `to_json_pretty` return `String`, not `Result<String, String>`.** They were the only two public functions
  that did not return `SheetsDiffError` — and the `Err` was unreachable: the serialised shape contains no maps or sets (so
  `serde_json`'s one structural failure, a non-string map key, cannot arise), every `Serialize` in the model is derived (no custom
  impl can error), non-finite floats serialise as `null` rather than failing (`CellValue::Number(f64)` is the only float), and the
  output is built in memory. The cost of the `Result` was downstream: the CLI carried an error arm that exited 2 for a
  serialisation failure, which could only be tested by injecting a fault into a scratch copy. That arm is gone; **the CLI's
  `--format json` exit codes and output are unchanged** (compared over eleven input classes, and byte-for-byte on all 19 corpus
  scenarios). **Migration — the rare break that makes your code shorter:** delete the `?` or `.unwrap()`:
  ```rust
  let json = to_json(&diff)?;   // 2.x
  let json = to_json(&diff);    // 3.0
  ```
  Their docs state the four conditions, and that **a future model field that broke one of them — a `HashMap`, a custom `Serialize`
  — would bring the `Result` back**, which is a break; `tests/json_infallible.rs` pins the runtime-checkable ones.
- **`CellAddress` and `ComparedRange` are `#[non_exhaustive]`.** `ComparedRange` is a *result* field (`SheetDiff::compared_range`),
  and `CellAddress` is `CellDiff::address`; neither was marked, so a field added to either would have been a break forever. The
  same trade as the options structs: a struct expression naming either no longer compiles from outside the crate, and in exchange a
  future field is additive. **Migration:** make a `CellAddress` with `CellAddress::new(row, col)` (1-based, returns `None` if out of
  range, derives `a1` so the fields cannot disagree) and a `ComparedRange` with `ComparedRange::empty()` or
  `ComparedRange::union(old_start, old_end, new_start, new_end)`. Reading their public fields, and assigning them on a value you own,
  work as before. The six view types in `output::view` are **not** changed here.

### Removed

- **`SheetMatchReason::ExactName`, `::ContentSimilarity` and `::IndexAndContent`.**
  `ExactName` and `ContentSimilarity` were never constructed by anything, and `ExactName`
  could not have been: the enum appears only inside `Renamed` and `RenamedAndMoved`, and a
  rename is not an exact-name match. `IndexAndContent` is replaced, not aliased — a
  deprecated alias for a false statement is still a false statement. Migration is under
  Changed above.
- **Four `DiagnosticKind` variants that nothing could produce, and their codes.**
  `DiagnosticKind::code()` tells callers these strings are the stable programmatic surface and
  to match on them; four of the eleven listed could never arrive. The table now lists the seven
  that can, and every one of the seven is produced by a test. Removed, with the code string each
  carried:

  | Variant | Code string |
  |---|---|
  | `DiagnosticKind::FormulaCachedValueUnverified` | `"formula_cached_value_unverified"` |
  | `DiagnosticKind::UnsupportedCellValue { detail }` | `"unsupported_cell_value"` |
  | `DiagnosticKind::DateTimeNotNormalized` | `"datetime_not_normalized"` |
  | `DiagnosticKind::LimitTruncatedCells { limit, observed }` | `"limit_truncated_cells"` |

  `LimitTruncatedCells` was structurally impossible — a cell limit returns
  `Err(LimitExceeded)`, so there is no truncation to report. `UnsupportedCellValue`'s one use,
  the duplicate-alignment-key condition, moved to `DuplicateAlignmentKey` in 2.3.0 and nothing
  replaced it. `FormulaCachedValueUnverified` was *specified* by RFC-018 ("may emit") and never
  implemented; `DateTimeNotNormalized` was never constructed. **Two different breaks, and the
  second is silent:** a caller matching a removed **variant** no longer compiles (the intended
  signal); a caller matching a removed **code string** compiles unchanged and simply stops
  matching, because a string comparison cannot be checked at build time. If you match on any of
  the four strings above, delete that arm — it has never run.
- **`SourceKind::Unknown`.** Nothing constructed it: `SourceDescription` is an output the crate
  builds itself, at one of the three entry points, which set `Path`, `Bytes` or `Reader`. The enum
  is `#[non_exhaustive]`, so a future source kind arrives as its own variant, not as a fallback
  to `Unknown`. A caller matching `SourceKind::Unknown` no longer compiles.

- **`DiffOptionsBuilder::number_compare`.** It was `number_compare_policy` under a second name — same
  argument type, same field. The naming rule, settled once: a setter for a `…Policy`-typed option is
  named for its type in snake_case (`number_compare_policy`, `numeric_type_policy`,
  `type_mismatch_policy`, and now `date_compare_policy`); every other setter keeps the name it had.
  **Migration:** rename `.number_compare(p)` to `.number_compare_policy(p)`; the effect is identical.
- **`DiffOptionsBuilder::build_with_matching`** — and this one is a bug fix as well as a removal. It
  assigned the whole `MatchingOptions`, so it **silently discarded a `sheet_matching` set earlier in the
  chain**: `.sheet_matching(ExactNameOnly).build_with_matching(..)` ended with the default
  `ExactNameThenConservativeRename`. If you wrote that, your code may have been losing a setting.
  **Migration:** chain the two setters — `.sheet_matching(m).alignment(a).build()` — which replaces
  `build_with_matching(MatchingOptions { sheet_matching: m, alignment: a })` and keeps both, in either
  order. (If you only ever set the alignment, `.alignment(a).build()` suffices.)

- **Four comparison settings that could only fail, and the option that could only hold its default.**
  `DiffOptions::validate()` rejected all four unconditionally, so a caller who selected one received
  `Err(InvalidOptions)` and nothing else:
  - `FormulaCompareMode::NormalizedText` and `::RawAndNormalized` — the first's documentation promised "a
    normaliser feature"; there is no such feature and none is planned. `FormulaCompareMode` keeps `RawText` and
    `Ignore`, which work.
  - `FormatCompareMode::NumberFormatOnly` and `::AllAvailable` — and, with them, **the whole
    `FormatCompareMode` enum, `ComparisonOptions::format` and `DiffOptionsBuilder::format_compare`**.
    `comparison.format` was read in exactly one place, `validate()`, to reject everything but `Ignore`: a public
    option whose only usable setting was the one you get by not setting it. A single-variant
    `FormatCompareMode { Ignore }` would have preserved that, so it goes. RFC-022 (styles and formatting) is not
    withdrawn; when it is implemented the option returns, and — because the options structs become
    `#[non_exhaustive]` in this same release — **adding it back will not be a breaking change**.

  **Nothing to migrate to:** a caller who set any of these was already receiving an error. Remove the call.
  **Three breaks, and they are separate.** Naming a removed variant, `FormatCompareMode` or `format_compare` no
  longer compiles (the intended signal). **Constructing `ComparisonOptions` with a struct literal no longer
  compiles**, because a field is gone — unavoidable here, and the last time for options: see the options-structs
  entry. And `validate()` now has nothing left to reject, so **no combination of options is currently invalid**
  and `build()` cannot fail today; it still returns a `Result`, and `SheetsDiffError::InvalidOptions` remains, for
  the next option that can be set to something unusable.
- **`AlignmentMode::HeaderColumn`.** It was `RowKey { columns: vec![1] }` under another name:
  `header_column_alignment` delegated to `row_key_alignment` with `columns = [1]` and never read a header, and its
  name promised column identity from header names — there is no column alignment anywhere in this crate.
  **Migration, exact:** replace `AlignmentMode::HeaderColumn` with `AlignmentMode::RowKey { columns: vec![1] }`.
  The result is identical (proved on five comparisons where alignment changes the outcome, against the recorded
  output of the removed mode). Column alignment was a design goal of RFC-011 that was never built; RFC-011's Status
  now says so, and the goal remains open.

- **`Severity::Error`, and the error count that could only ever be zero.** No diagnostic the engine produces is
  an error — every push site emits `Info` or `Warning`, because a condition that stops a comparison is a
  `SheetsDiffError` and produces no result (RFC-005's two-tier model). So `render_summary`'s line
  `diagnostics: N error(s), M warning(s)` printed an `N` that was 0 on every run for every workbook, and a reader could
  fairly infer that errors are possible and they got lucky. Removed: `Severity::Error`, `DiagnosticSummary::errors`,
  the `"ERROR"` prefix in the unified renderer, and the `N error(s)` half of the line. **Serialised surface changes**
  (`--format json` shipped in 2.6.0): `summary.diagnostics` loses `errors` — `{"errors": 0, "warnings": 2, "info": 5}`
  becomes `{"warnings": 2, "info": 5}`; a consumer reading `errors` was reading a constant. **The CLI's summary line
  changes shape**, for anyone parsing it: `diagnostics: 0 error(s), 2 warning(s)` becomes `diagnostics: 2 warning(s)`,
  and, as before, the line is absent when there are no warnings. Rust callers: `Severity::Error` and `.errors` no longer
  compile; a `match` on `Severity` with only `Info`/`Warning`/`Error` arms loses the `Error` arm; `Severity::Info <
  Severity::Warning` still holds, so `min_severity`'s `>=` is unchanged. `Severity` and `DiagnosticSummary` are
  `#[non_exhaustive]`, so adding a level or a count later is not a break — but "error" would contradict the model.
- **Three error values nothing constructed:** `SheetsDiffError::UnsupportedFormat`, `SheetsDiffError::Internal` and
  `OpenErrorKind::Locked`. `UnsupportedFormat` duplicated `OpenWorkbook { kind: NotXlsx }`, which is what a
  non-`.xlsx` file actually produces; `Internal` was an escape hatch for our own bugs that was never needed
  (`SheetsDiffError` is `#[non_exhaustive]`, so re-adding is not a break); `Locked` names a real condition — a file
  held open by Excel — that this crate never detected (it needs raw per-platform OS error codes, which is a feature)
  and reports as a permission error or `Other`. **No exit code changes**: a non-`.xlsx` file still exits 3 (via
  `NotXlsx`), a missing file 2, a corrupt or encrypted workbook 3 — the removed arms could not have been reached.
  A `match` naming a removed variant no longer compiles; **a `_` arm you already had now also covers nothing more**, so
  nothing silently changes meaning.

### Documentation

- **The public values that stay although the engine never produces them are now documented as
  what they are.** `DiffStage::{Open, Normalize, Aggregate}`, `CellError::Other` and
  `ObjectCompareMode::CompareAvailable` say what cannot happen and what they are kept for.
  **`DisplaySource::ReaderProvided` and `::ApplicationProvided` are documented the other way
  round: they are not unreachable, they are yours to construct** — `CellDisplay::new` is public
  and `source` is a public field; the crate only ever sets `SheetsDiffDefault`. RFC-018's "may
  emit `FormulaCachedValueUnverified`" now says it was specified and never implemented, and
  RFC-033's lexicon marks which listed values are live.
- **A migration guide from 2.6.0 to 3.0** (`docs/src/migration/v2-to-v3.md`, in the book under *Migration* beside the v1→v2 guide).
  One page that answers "what do I write instead" for every removal and every change a caller has to act on — including the
  four dead diagnostic code strings, which fail silently rather than at compile time, and the `..Default::default()` break, which
  breaks a pattern this project's own API guide showed. Its baseline is 2.6.0. **Every example is compiled and run** as part of
  `cargo test --doc` (the page is included in the crate's doctest harness), and its `compile_fail` examples name `E0639` (rustdoc
  enforces the code on nightly; on stable it only checks that the example fails), so the page cannot drift from the API it describes.

## [2.6.0] - 2026-09-25

**Minor release: the command-line tool no longer misses a difference it used to miss,
`DiffSummary::diagnostics` now agrees with the metrics, and the `cli` feature pulls in more.**

**The important one.** A workbook whose only difference from another was the *order* of its
sheets made `sheets-diff` exit `0` and print "no differences found", while its summary printed
`[moved]` lines beneath a headline saying `0 changed`. A pure sheet *rename* exited `1` and
rendered nothing beyond the two header lines. Both were present from 2.0.0 through 2.5.1. The engine reported both correctly
throughout; the exit condition and the unified renderer did not look. We found this ourselves,
in a readiness review; no user reported it. A script that treated exit `0` as "identical" will
now see `1` for a workbook whose sheets were only reordered, which is the correct answer, so
this release is a minor and not a patch.

**Two other behaviours change, and each is a reason for the minor on its own.**
`DiffSummary::diagnostics` used to count only workbook-level diagnostics; it now counts
sheet-level ones too, so its numbers rise on any workbook that has them, and it no longer
disagrees with `DiffMetrics::diagnostics_emitted`. The unified renderer now shows the warnings
among them, including the two whose job is to say the diff may be wrong, and the summary counts
them. And the `cli` feature now enables
`serde` and `chrono`, so that the installed binary's formats and values do not depend on how it
was compiled; it changes what `--features cli` pulls in and nothing about `default`.

**And the features.** `sheets-diff --format json`. `DiagnosticOptions::min_severity` and
`--no-warnings` now do something; both were public, documented and read by nothing from 2.0.0
through 2.5.1. Two new `DiffOptionsBuilder` methods, `min_severity` and `alignment`. The
command-line tool is now documented as installable: `cargo install sheets-diff` installs
nothing and exits `0`, and `cargo install sheets-diff --features cli` is the command that works.
The Documentation entry corrects a claim of ours: `Limits::hardened()` was documented as a
guarantee it does not give.

### Added

- **`DiffOptionsBuilder::min_severity` and `DiffOptionsBuilder::alignment`.** The
  `DiffOptions` documentation says to construct via `DiffOptions::builder()`, and the builder
  had no method for the diagnostic filter or for the alignment mode. Both were settable — the
  fields are public — but only by reaching past the advertised entry point. `min_severity`
  takes an `Option<Severity>`, so `None` (the default) can be said; `alignment` takes an
  `AlignmentMode` and leaves `sheet_matching` alone in either call order.
  Purely additive: no existing method, field, default or behaviour changed, and field
  assignment still works. **The builder still does not cover every option**, and its
  documentation now says which: `comparison.value.date` (`DateComparePolicy`) has no
  builder method at all, so assign the field, and `limits.max_cells_read` is set only through
  `limits(Limits { .. })`. `alignment` was already settable through `build_with_matching`,
  which replaces the whole `MatchingOptions` and so discards a `sheet_matching` set
  earlier; the new `alignment` method does not.

- **`DiagnosticOptions::min_severity` now works, and `--no-warnings` now does
  something.** Both were public and documented and read by nothing, from 2.0.0
  through 2.5.1; a caller who set either observed no change. They are two options
  with two meanings, and the difference is the point:
  - **`min_severity` is a *collection* filter.** A diagnostic below it is not kept:
    it is absent from `WorkbookDiff::diagnostics` and every `SheetDiff::diagnostics`,
    with no renderer involved, and **the counters follow what was kept** —
    `DiffSummary::diagnostics` and `DiffMetrics::diagnostics_emitted` count what
    survived, not what the engine generated. Its default is `None` (collect
    everything). It is applied once, in `src/diff.rs`, after every vector is
    assembled. A caller who had set it and seen nothing will now see the filter — that
    is the fix, not new behaviour to opt into. Serialised output (`serde`) for such a
    caller changes accordingly. It can be set with `DiffOptionsBuilder::min_severity`
    (above) or by assigning the field.
  - **`--no-warnings` is a *display* control.** It omits the diagnostics section of
    the output and changes nothing else: the summary line's
    `diagnostics: N error(s), M warning(s)`, `summary.diagnostics`, and the exit code
    are all unchanged. It is deliberately **not** `min_severity = Error`, which would
    have made the flag report zero warnings for a workbook that has them.

- **`sheets-diff --format json`.** RFC-013 specified it and the library half
  (`output::json::to_json_pretty`) existed; the CLI offered only `summary` and
  `unified`, and the RFC's Status did not say so. The output is the library's own
  pretty-printed serialisation of the whole result — nothing else reaches stdout, an
  error leaves stdout empty with the message on stderr (a serialisation failure exits 2,
  and never falls back to another format), and the exit code is exactly what the same
  comparison gives under any other format. `--no-warnings` applies to it: the
  `diagnostics` arrays are emptied and the counts in `summary` stay. **The JSON shape is
  stable within 2.x**: minors may add fields or variants (the types are
  `#[non_exhaustive]`), and no existing field or variant name is renamed or removed
  within a major version. The values follow the model — `CellDateTime.iso` is a
  timestamp string in the installed binary, and `null` for a library consumer that has not
  enabled `chrono`.

- **Installing the command-line tool is documented.** The crate has shipped a `sheets-diff`
  command since 2.0.0, with documented flags and an exit-code contract, and never said how to
  get it. The obvious command, `cargo install sheets-diff`, installs **nothing** — `default`
  is empty and the binary requires the `cli` feature, so cargo prints a warning and **exits
  0**, which looks like success. The README and the docs now give the command that works,
  `cargo install sheets-diff --features cli`, and say why the binary is not built by default
  (the crate is a library first, so a library consumer does not pay for `clap`).

### Changed

- **The `cli` feature now enables `serde`.** The binary's `--format json` needs it, and a
  CLI whose advertised formats depended on how it was compiled would list `json` in one
  build's `--help` and not in another's, at the same version. It is additive for a library
  consumer (more trait impls, never fewer), but it changes what `--features cli` pulls in —
  `serde` and `serde_json` — so it is named here for anyone auditing a dependency tree.
  `serde` is still off by default; only `cli` gained it.
- **The `cli` feature now also enables `chrono`, and a `--features cli` build now prints
  date cells as timestamps.** `--format json` (new in this release) would otherwise have
  printed `"iso": null` for every date and time in the build that
  `cargo install sheets-diff --features cli` produces, because `CellDateTime.iso` is
  populated only under `chrono`. `cli` therefore enables both `serde` and `chrono`, so
  `--features cli` alone is the whole, correct binary and there is exactly one binary
  configuration. It adds `chrono` (and `calamine/chrono`) to what `--features cli` pulls
  in; it does not change `default`, which stays empty, and the resolved dependency set in
  `Cargo.lock` does not change.
  - **For `--format json`, no released behaviour changes:** it has not been published, so
    nobody can have depended on a `null`. That is "fixed before release", not "fixed".
  - **For the text formats, released behaviour does change.** A cell's displayed value is
    its timestamp when `iso` is populated and its Excel serial number when it is not, so
    a `--features cli` build of 2.5.1 or earlier printed a date cell as a serial number
    and this release prints the timestamp. On the `date_column` corpus scenario,
    `sheets-diff old.xlsx new.xlsx --format unified` printed, from a 2.5.1
    `--features cli` build:

    ```
    -A2	45458
    +A2	45823
    ```

    and prints now:

    ```
    -A2	2024-06-15T00:00:00
    +A2	2025-06-15T00:00:00
    ```

    This affects anyone who built the command-line tool from source with `--features cli`
    alone, at 2.5.1 or earlier, and reads or parses `--format unified`. A 2.5.1 build that
    also enabled `chrono` already printed the timestamp, and a library caller's values are
    unchanged: nothing about the library's features changed.
- **The CLI now exits 1 when two workbooks' sheets were reordered.** A pure reorder
  used to exit 0 — "no differences found" — while the summary printed `[moved]` lines
  directly beneath a headline saying `0 changed`. The engine was right throughout
  (`SheetChange::Moved` and `DiffSummary::sheets_moved` exist); the exit condition
  listed `cells_changed`, `sheets_added`, `sheets_removed` and `sheets_renamed` and left
  out the moved count. **This is a change to the exit contract, not only a fix:** a
  script that treated exit 0 as "identical" will now see 1 for a workbook whose sheets
  were only reordered. That is the correct answer. The condition is now derived from the
  changes themselves — any sheet that is not `Unchanged`, or that carries a cell diff —
  rather than from a hand-picked list of counters, so a new kind of sheet change cannot
  silently exit 0 again. Differences that exist only as diagnostics (a defined name, a
  sheet's visibility) still exit 0; that is unchanged and is an open question. The
  defect was present from 2.0.0 through 2.5.1. The `--help` exit-code text and the
  migration guide's table now say what makes a `1`.
- **`--format unified` (and `render_unified`) renders a sheet whose only change is
  structural, and the summary headline counts moved sheets.** A sheet that was only
  reordered or renamed was dropped from the unified output: a pure rename exited 1 and
  printed nothing beyond the two header lines, so the exit code and the renderer
  contradicted each other in one invocation. Such sheets now render `[moved: position 1
  → 2]`, `[renamed: 'Before' → 'After']`, or, for both, `[renamed: 'B' → 'C'; moved:
  position 2 → 1]` (positions are 1-based tab positions). A sheet with no difference at
  all still produces no hunk. **The summary headline gained a field:** it reads
  `sheets : 0 added, 0 removed, 0 renamed, 2 moved, 0 changed`, so anything that parses
  that line sees one more count. Both output changes affect the public
  `output::text::{render_summary, render_unified}` as well as the CLI, and were present
  from 2.0.0 through 2.5.1.

### Fixed

- **Diagnostics attached to a sheet reached no output.** `DiffSummary::diagnostics`
  counted only the workbook-level vector, and neither text renderer looked at
  `SheetDiff::diagnostics`. That hid the two warnings whose whole job is to say the
  diff you are reading may be wrong: `alignment_bound_exceeded` (the sheet fell back
  to positional comparison) and `duplicate_alignment_key` (rows may have been paired
  wrongly) — both sheet-level, both `Warning`. It also made the summary disagree with
  `DiffMetrics::diagnostics_emitted`, which has always summed both levels. Present
  from 2.0.0 through 2.5.1. **This changes default output for library callers:**
  - `DiffSummary::diagnostics` now counts sheet-level diagnostics, so its numbers rise
    on any workbook that has them. On the corpus, `chart_sheet` goes from `info: 1` to
    `info: 5` and `typed_values` from `info: 1` to `info: 2`; nothing else moves, and
    the total now equals `diagnostics_emitted` (it did not before). A workbook of 40
    plain numeric cells per side goes from `info: 1` to `info: 81`, because
    `formula_unavailable` is pushed per numeric cell.
  - `render_unified` shows sheet-level warnings and errors in its diagnostics section,
    naming the sheet (`[WARN] duplicate_alignment_key (sheet 'Data') — …`), where it
    previously had no section for them. `render_summary`'s `diagnostics:` line counts
    them.
  - **This fix, by itself, does not change the CLI's output.** It has no alignment option,
    so it can never produce a sheet-level warning, and the only sheet-level diagnostic it
    can produce is `Info`, which neither renderer prints. Checked across all 19 corpus
    scenarios in both formats, against the tree immediately before this fix:
    byte-identical. That is a statement about this fix alone; the CLI's output does change
    in this release for the reasons listed under Changed.

### Documentation

- **`Limits::hardened()` is no longer documented as a guarantee it does not give.**
  Its rustdoc said that opting in bought "a guarantee that no workbook — hostile or
  merely huge — can demand unbounded time or memory", and the API guide recommended
  it for untrusted input without saying what remains uncovered. Neither is true: two
  known paths sit outside every bound `Limits` defines. One is decompression within
  `max_input_bytes`, which limits the *compressed* input — how far a small archive
  expands is decided by the `zip` crate, and this crate does not cap it. The other is
  styled blank cell records, which `max_cells_read` does not count and which cost time
  rather than memory. **The rustdoc sentence was wrong from 2.3.0, when `hardened()`
  was introduced, and the API guide's echo of it from 2.4.1 — through 2.5.1 in both
  cases.** `hardened()` itself is unchanged: it sets the same six bounds to the same
  values, each checked before the resource it limits is spent. Both places now say
  what is and is not bounded, and point at the threat model's two residual-risk
  entries (*The zip container* and *Sheet reading*) instead of restating them.

## [2.5.1] - 2026-09-24

**Patch release: a sheet is now read in memory proportional to its populated
cells, and the limit that should have bounded that is checked before the
allocation rather than after it.** ForskScope reported that a workbook of a few
kilobytes, with two populated cells, aborted the calling process. We did not
observe an abort ourselves; we reproduced the mechanism with a same-shaped fixture
of about 5.3 KB, which asked for about 646 MB on the previous code. Every published
2.x release, 2.0.0 through 2.5.0, read each sheet through a dense range covering the
bounding box of its populated cells, so one populated cell far from the rest of the
data set the size of the allocation — and `max_cells_read` and the cancellation
poll both ran only after it, so no `Limits` setting could mitigate it. Both are
fixed.

No public API changed, and **no comparison that previously succeeded now
fails**: `cells_read` keeps its meaning, so a workbook refused by
`max_cells_read` before is refused now and one accepted before is accepted now —
what changes is that the refusal arrives before the allocation instead of after
it. The two observable changes are listed under Fixed. The rest
of the release is the record: two cancellation tests that still passed with the
poll they name removed are rebuilt so that each fails on it, and documentation that
contradicted this release's own measurements or patch is corrected — including two
public doc comments the streaming patch itself made false.

### Fixed

- **A workbook with a populated cell far from the rest of its data could abort
  the calling process; sheets are now read by streaming, so memory follows the
  populated cells.** Every published 2.x release, 2.0.0 through 2.5.0, read each
  sheet through calamine's `worksheet_range` and `worksheet_formula`. Both return
  a *dense* range: rows × columns of the bounding box of the populated cells,
  32 bytes per position, whatever the sheet actually contains. ForskScope reported
  that a 5.4 KB workbook with two populated cells aborted the calling process. This
  crate's fixture of that shape requested about 646 MB on the pre-fix code, and a
  stray cell at Excel's maximum position would ask for roughly 550 GB. Neither
  `max_cells_read` nor the cancellation poll could help: both lived in a loop over
  the finished range, so they ran only after the allocation they exist to prevent,
  and no `Limits` setting could mitigate it. The read now streams into the sparse
  map (`Xlsx::worksheet_cells_reader`), in one pass for values and one for formula
  text, and both checks sit inside the loop that spends the resource. Two
  observable changes come with it:
  - **`LimitExceeded { limit: CellsRead, observed }` reports a different number.**
    `observed` is now the running bounding-box area of the populated cells at the
    cell that broke the bound; it used to be `max + 1`, because the old count was
    incremented one position at a time. The limit keeps its meaning — the area of
    the bounding box of a sheet's populated cells, summed across sheets and sides —
    and now fires before anything proportional to that area exists. Code that
    matched `observed == max + 1` no longer matches.
  - **The cancellation poll counts streamed cell records, not positions of a dense
    range.** Every record read counts toward the 50,000-record interval, blank or
    not. A sheet with a huge bounding box and few cells no longer reaches the
    interval — and no longer takes any time to iterate either.

  The fixture corpus is unchanged. The threat model now records this surface and
  the affected range (see Documentation).

### Documentation

- **The threat model lists the sheet-reading surface it had omitted.** It names
  the dense-range allocation, that `max_cells_read` fired *after* the spend — the
  inverse of the pattern the document credits `max_alignment_product` with — that
  the defect was present in 2.0.0–2.5.0, and what streaming does and does not
  bound. It also adds two rows to the verification map.
- **The API guide no longer says `compare_bytes` roughly doubles peak memory.**
  That sentence shipped in 2.4.1 and was retracted in 2.5.0's release notes and in
  the threat model, but the guide — the page users are pointed at — kept it. It now
  states the measured figure (2.6–4.8% above `compare_paths` at 10,000 cells and up)
  and carries an explicit correction for anyone who chose an entry point on the
  strength of the old claim. The reader-input section's "peak memory is one copy of
  the file's bytes" is corrected the same way.
- **The non-goals page is current as of 2.5.x.** It still said "current as of
  2.4.x" and listed cancellation granularity as an open gap in RFC-024 after 2.5.0
  had closed it. The RFC-024 row now names the gaps that RFC still has.
- **Two more stale threat-model statements are corrected.** Source-path privacy is
  described as what `tests/source_path_privacy.rs` actually asserts (and what it
  does not), rather than "not verified by a dedicated test"; and
  `cell_map_to_align`, deleted in 2.5.0, is no longer named as a current memory
  cost.
- A comment in `tests/streaming_read.rs` that overstated the pre-fix allocation
  ("over a gigabyte", "a hundred times the threshold") now gives the measured
  figures. No test logic changed.
- **Three descriptions that the streaming read itself falsified are corrected.**
  Unlike the corrections above, these were true until this release's own patch made
  them false. (1) `DiffMetrics::cells_read` was documented as every cell "physically
  visited", empty ones included. It is the **area of the bounding box of each
  sheet's populated cells**, worked out from the box's corners; no empty position is
  visited. The value is unchanged and the contrast (5,200 against 2 on the
  `sparse_range` fixture) is kept. (2) The `Cancellation` docs and the poll-interval
  constant said the poll happens "every 50,000 cells" and bounds latency to "roughly
  100 ms". The read poll now counts streamed cell records, blank or not, and that
  figure was derived on the dense read and has **not been re-measured**; it is now
  stated as provenance, not a guarantee, and `performance.md`'s matching "≈ 95 ms"
  says the same. (3) The API guide's "No streaming" now says the *input bytes* are
  not streamed. One further description of the dense read, in `performance.md`, was
  found while doing this and is annotated. Nothing about behaviour changed.

## [2.5.0] - 2026-08-17

**Measurement release.** Four questions this project had reasoned about for four
releases were measured instead, and three of the four answers differed from what
reading the code suggested.

**The one that mattered was not a performance number.** Cancellation was
described — in `Cancellation`'s own doc comment and in RFC-024's status — as a
*latency* limitation: polled once per sheet pair, so observed late on a large
sheet. It was not late. On any workbook with exactly one sheet, which is the
ordinary shape of a spreadsheet, there was no second checkpoint to reach and a
cancellation request was **never observed at all**. RFC-012 has existed since
2.0.0 because GUI applications need users to be able to cancel; it did not work
in the common case. That is fixed, and it is the reason this release is a minor
rather than a patch — a comparison that previously ran to completion despite a
cancel request now returns `Err(Cancelled)`.

**Peak memory for non-`Positional` comparisons drops by roughly a third.** Row
alignment cloned every `CellValue` in both sheets into a second map, so that it
could read a display string off values it could have borrowed. Measured at
32.7–33.9% of peak; now **0.0%**, with `Positional` peak byte-identical as the
control. No observable result differs.

**And a claim of ours turned out to be wrong.** The threat model said
`compare_bytes` doubles peak memory. Measured, it is 2.6–4.8% — the raw bytes
are held twice, but they are a small fraction of a peak dominated by the
normalised representation both entry points build identically. The claim was
inferred from reading the code, and it had been repeated to the only known
consumer. It is corrected.

Two further optimisation candidates were **declined on their measurements** and
recorded with their numbers rather than deferred again. The full method, figures
and reasoning are in `docs/src/maintainers/performance.md`, alongside the first
v1.2-vs-v2 benchmark comparison this project has published.


### Added

- **`docs/src/maintainers/performance.md` — peak memory and cancellation
  latency, measured rather than inferred (M7 Handoff 01).** Four questions
  RFC-024 and RFC-012 had only been reasoned about from reading the code are
  now answered from a `#[global_allocator]` high-water-mark harness
  (`benches/memory.rs`, a new `cargo bench --bench memory` target, no new
  dependency): `compare_bytes`'s copy adds 2.6–4.8% of total peak at
  realistic scale, not a doubling (the threat model's existing "doubling
  peak memory" claim overstates the practical impact); `cell_map_to_align`'s
  clone costs +33% of peak, linear, paid only by non-`Positional` alignment
  modes; sparse-vs-dense `BTreeMap` overhead is +12.4% per populated cell,
  a real but moderate-priority candidate; and cancellation, timed at
  ~565 ms worst case for the largest single-sheet workbook measured, is
  structurally unobservable for any workbook with exactly one sheet — the
  common case, not the exception — since `check_cancel` fires exactly once
  per sheet pair and a single-sheet comparison never reaches a second
  checkpoint. **No library code changed to produce this report** — `src/`
  is untouched; this unit measures only, and scopes M7's remaining units.

### Changed

- **Peak memory for non-`Positional` comparisons drops materially — the
  alignment clone is deleted, not reduced (M7 Handoff 04).** `RowKey`,
  `RowSignature`, and `HeaderColumn` alignment modes previously cloned every
  `CellValue` in both sheets into a second `BTreeMap` (`cell_map_to_align`),
  measured at +33% of peak, purely so alignment could read
  `display_string()` off two cells' worth of values. Alignment now borrows
  the same `CellMap` the compare loop already holds; `cell_map_to_align` and
  the private `AlignCellMap` type alias are gone. Re-measured with the same
  isolation unit 01 used: the delta collapses from 32.7–33.9% of
  `Positional` peak to 0.0% at both row counts tested (500 and 5,000 rows) —
  see `docs/src/maintainers/performance.md`. **No observable result
  differs** — same diff results, same row mappings, same diagnostics, fixture
  corpus byte-identical; `Positional` comparisons (the default) were never
  affected and their peak is unchanged. No public API change: `mod align`
  remains private.

### Fixed

- **A comparison that previously ran to completion despite a cancellation
  request, on any workbook with exactly one sheet, now returns
  `Err(SheetsDiffError::Cancelled)` (M7 Handoff 03).** `Cancellation::is_cancelled()`
  was polled only once per sheet pair, before that pair's work began; a
  workbook with more than one sheet observed a cancellation request at the
  next sheet's checkpoint, but a single-sheet workbook — the ordinary shape
  of a spreadsheet — had no next checkpoint to reach, so the comparison
  always completed and returned `Ok`, no matter when cancellation was
  requested. Polling is now also performed at a 50,000-cell interval inside
  both the read phase and the compare phase of each sheet, derived from a
  100 ms target latency against unit 01's measured ~1.9 µs/cell budget
  (worst case ≈ 95 ms on the largest ladder point). Measured overhead with
  and without a `Cancellation` configured is reported in
  `docs/src/maintainers/performance.md`. **This is an observable behaviour
  change** for any caller that set a `Cancellation` and relied — knowingly
  or not — on it being ignored mid-sheet; there is no reasonable code
  depending on that, and this is a bug fix (a documented feature now works
  as documented), not a compatibility event. `Cancellation`'s doc comment
  and RFC-024's Status line are corrected to match.

### Documentation

- **RFC-027's last named gap closed: a v1.2-vs-v2 benchmark comparison
  (M7 Handoff 02).** New `benches/v1_2_comparison.rs` (`cargo bench --bench
  v1_2_comparison`) drives both versions through their path-based entry
  points — `Diff::try_new` (v1.2, a new dev-dependency,
  `sheets-diff-v1_2 = "=1.2.0"` from crates.io) and `compare_paths` (v2).
  **Confound 1 (the dependency differs) is eliminated by construction, not
  bounded**: v1.2.0's loose `calamine = "0"` pin lets Cargo's resolver unify
  both versions onto the same calamine 0.36.1 already in this workspace's
  lockfile — confirmed with `cargo tree -i calamine`, not assumed — so both
  sides of every number below run on the literal same calamine code, a
  stronger outcome than the separate 0.35-vs-0.36 measurement the handoff
  anticipated needing. The other three confounds (differing capability,
  v1.2 having no benchmarks of its own, v2's cancellation-polling counter
  M7 Handoff 03 added) are each stated explicitly rather than folded into
  one number. Per-scenario results across three shapes, not a single
  aggregate: v2 is consistently **20–38% slower in time** across every
  shape (typed normalisation, alignment, diagnostics, and metrics tracking
  that v1.2's string comparison never does), but **peak memory does not
  move in one direction** — `+126.5%` on `tall`, the largest gap this
  report found on any dimension, versus `−21.1%` on `sparse`, reproducibly,
  on the same measurement. An aggregate ratio would have hidden that
  reversal entirely. Both versions independently confirmed to agree on
  changed-cell count for an unambiguous fixture before any of the above was
  trusted. `cargo deny check` passes with the new dev-dependency —
  `multiple-versions-include-dev` defaults to false, so the calamine
  0.35/0.36 possibility this could have raised doesn't apply once the
  versions unified to begin with. Commit measured: `c1422ea` (at or after
  `db88706`, M7 Handoff 03's merge, since Handoff 03 changed the exact
  per-sheet loops this comparison benchmarks). Full report:
  `docs/src/maintainers/performance.md`. No library code changed; the
  fixture corpus is untouched.

## [2.4.1] - 2026-08-17

**Documentation and verification release.** No behaviour change, no API change:
the comparison engine, the public types and every diff result are identical to
2.4.0. What changed is what can be checked.

Two **MUST** requirements are met for the first time since v2.0.0 — NF-024 (the
API documented with examples for path, reader, bytes, options and formatter
usage) and NF-026 (non-goals and limitations documented clearly) — along with
NF-027's comparison semantics.

The examples are not decoration. Every Rust block in `docs/` is compiled by CI
on every feature combination and at the declared 1.88 MSRV floor, and the five
semantics examples **execute** against the fixture corpus and assert on real
output — so a change that alters what a comparison reports fails the
documentation before it reaches a consumer. Before this release, the migration
guide's eleven code blocks were compiled by nothing, and exactly one of them
compiled.

Two rules the project has stated for years also became enforceable rather than
merely written down: the library core must not write to stdout or stderr (now a
CI gate that cannot be waived), and source-path privacy is now tested rather
than asserted.


### Added

- **CI now fails the build if library core writes to stdout or stderr
  (M5).** RFC-016, RFC-005, and RFC-013 have stated this prohibition since
  v2.0.0; nothing enforced it — `println!`, `eprintln!`, `print!`,
  `eprint!`, `dbg!`, or a direct `std::io::stdout()`/`std::io::stderr()`
  call could all be added to any file under `src/` tomorrow without any
  check objecting. A `clippy::disallowed_macros` + `clippy::disallowed_methods`
  gate, scoped to `cargo clippy --lib` via a dedicated `CLIPPY_CONF_DIR`
  (`.github/clippy-no-stdout/clippy.toml`), now runs in CI's `lint` job and
  fails the build on any of them. `src/main.rs` (the CLI, RFC-013's sole
  sanctioned exception) is excluded structurally — it is a separate target,
  never compiled by `--lib` — not by an in-code `#[allow]`. Demonstrated
  failing on a deliberately introduced `println!` and a deliberate direct
  `std::io::stdout()` call before this landed; no `src/` file changed. This
  is not a fix — nothing under `src/` was ever in violation.

  **The gate cannot be waved through.** `src/lib.rs` now carries
  `#![forbid(clippy::disallowed_macros, clippy::disallowed_methods)]`
  alongside its existing `#![forbid(unsafe_code)]`. Without it, the scoped
  gate's own `-D warnings` failure message suggests its own bypass —
  `#[allow(clippy::disallowed_macros)]` on the offending function silenced
  it and the gate exited 0, found during this gate's own review. `forbid`
  turns that attempt into `error[E0453]` under any `cargo clippy`
  invocation — the `forbid`/`allow` conflict is resolved by the compiler
  before lint configuration is consulted, so it fires whether or not the
  scoped gate's `disallowed_macros`/`disallowed_methods` paths are loaded,
  and an inner `#[allow]` cannot downgrade it; `deny` would not have.
  Demonstrated with the same attribute against a deliberate `println!`,
  reverted. **`cargo build` alone does not catch it** — `rustc` does not
  evaluate `clippy::` tool-lint level conflicts when clippy is not the
  driver, so a build without clippy in the loop would still succeed with
  the bypass in place; the protection is clippy-scoped, not build-wide.
  Costs nothing where it doesn't apply: with no config loaded outside the
  scoped gate, `cargo build --all-features` and the unscoped `cargo
  clippy --all-targets --all-features -- -D warnings` both still pass
  unchanged on a clean tree.

  **Indirection through a named function pointer is caught, not a gap.**
  `let f: fn() -> std::io::Stdout = std::io::stdout;` still fires
  `disallowed_methods` at the point `std::io::stdout` is named — naming is
  unavoidable in any indirection starting from a disallowed path, so this
  route was never open. (An earlier review of this gate listed it as an
  unverified blind spot; it has since been verified closed.)

- **Source-path privacy is now tested (M5).** `lib.rs` has documented, in
  specific prose, that `compare_paths` never leaks a caller's directory —
  only the file name reaches `SourceDescription.display_name`, a non-UTF-8
  file name yields `None` rather than panicking, and byte/reader inputs
  carry no path at all — since v2.0.0. Nothing verified any of it.
  `tests/source_path_privacy.rs` (five tests) now proves: a parent
  directory does not survive into `display_name` (asserted positively —
  the value *is* the file name, not merely "the directory is absent") and
  does not appear anywhere in the result, including `render_summary`'s and
  `render_unified`'s output; a non-UTF-8 file name (`#[cfg(unix)]` —
  constructing one needs `std::os::unix::ffi::OsStringExt`, so Windows CI
  does not exercise this specific test, though the underlying code path is
  platform-independent) yields `None` without panicking and the comparison
  still succeeds; an error rendered from a nested path (a missing file)
  carries the file name or `<unknown>`, never the directory; `compare_bytes`
  and `compare_readers` both carry no `display_name` at all. Each test was
  confirmed to actually discriminate — a deliberate regression (using the
  full path instead of just the file name) was introduced, three of the
  five tests failed with the leaked path visible in the failure output, and
  the regression was reverted. This is not a fix — the property held before
  this unit; it is now verified rather than believed.

- **`SheetsDiffError::EncryptedWorkbook` has its first test (M5).** The
  detection has existed since v2.0.0 and gained a dedicated CLI exit code
  (M4 unit 03); nothing exercised any of it — no fixture in the tree was
  encrypted, and `grep -ri encrypted tests/` returned nothing. New fixture
  `tests/fixtures/corrupt/encrypted.xlsx`: not an `.xlsx` file and not
  encrypted — a minimal hand-built CFB (Compound File Binary) container
  with a single `EncryptedPackage` directory entry and no payload, which is
  the entirety of what calamine 0.36.1 checks for. No new dependency: built
  by a new `build_encrypted_workbook_fixture()` in `examples/gen-fixtures.rs`
  (pure byte construction, ~1500 bytes, regenerable with
  `cargo run --example gen-fixtures`) rather than committing an
  unreproducible binary or adding the `cfb` crate as a dev-dependency for a
  one-entry container simple enough to build by hand. Full provenance:
  `tests/fixtures/corrupt/README.md`. Six new tests: opening the
  fixture from either side yields `EncryptedWorkbook` with the correct
  `Side` (`tests/encrypted_workbook.rs`, both via `compare_bytes` and
  `compare_paths`); the rendered message names the condition
  ("password-protected") and the side, with a negative control confirming
  an ordinary corrupt-input error does not; the CLI exits 3 for it
  (`tests/cli.rs`, extending M4 unit 03's exit-code coverage). No existing
  fixture changed. This is not a fix — the detection worked before this
  unit; it is now verified rather than believed.

- **Every Rust example in `docs/` now compiles in CI (M6, NF-025).**
  `docs/src/migration/v1-to-v2.md` held 11 ```rust code blocks; nothing
  compiled any of them — no `include_str!`, no `mdbook test`, no docs job.
  `src/lib.rs` now `include_str!`s the guide into a `#[cfg(doctest)]`-only
  item, so `cargo test --doc` (part of every plain `cargo test`, which CI
  already runs on 5 feature combinations × 2 platforms) treats each
  ```rust fence as a doctest; `#[cfg(doctest)]` keeps the item — and the
  guide's text — out of every normal build entirely (absent from `cargo
  build`, `cargo clippy`, and `cargo doc`'s generated item index; confirmed,
  not assumed). Adding a future page needs one more
  `#[doc = include_str!(...)] #[cfg(doctest)]` item.

  **The 11-block tally**, checked individually rather than assumed:
  **2 already compiled unchanged**; **4 were legitimate v1 "before" code**
  (cannot compile against v2 by nature — re-marked ` ```text `, content
  untouched); **5 needed a fix to actually compile**, all in the harness
  sense (missing context, a missing import, or a real scoping bug in the
  example's own code — not a library defect; every referenced field and
  method was checked against current `src/` first). One of the 5 had a
  genuine bug: a `match` referenced a variable bound inside an `if let` one
  block above it, which would never have compiled — nested rather than
  rewritten. Two originally-mixed blocks (v1 and v2 code in one fence) were
  split into a `text` fence and a `rust` fence each, since a single fence
  cannot carry two classifications — 13 fences total after the split.
  Every compiling block needing state uses a hidden (`# `-prefixed)
  `compare_paths(...)` call and `no_run` — compiled, not executed, since
  doctests can't open files that don't exist in the sandbox; `#[non_exhaustive]`
  on every model type means no doctest can construct one by struct literal,
  so a real (uncalled) entry-point call is the only way to get one.
  Demonstrated the harness catching a real regression: a deliberately
  introduced reference to a nonexistent field failed
  `cargo test --doc` with `error[E0609]`, reverted.

- **NF-024 met: a new API guide, `docs/src/api-guide.md` (M6).** Linked
  from `SUMMARY.md` and the docs index. All five required categories, each
  with a compiled example: **path** (`compare_paths`), **reader**
  (`compare_readers`), **bytes** (`compare_bytes` — including its real,
  current cost: `to_vec()` roughly doubles peak memory over the path/reader
  routes, which don't hold the caller's original buffer alongside their own
  copy), **options** (`DiffOptions::builder()`, including
  `.limits(Limits::hardened())` — `DiffOptions::default()` leaves every
  linear bound unset, and an options example that never shows a limit
  being set is the gap that let untrusted input run unbounded before M2;
  links to the threat model rather than restating its reasoning), and
  **formatter** (`render_summary`/`render_unified`, always available, plus
  `output::json::to_json`/`to_json_pretty` behind the `serde` feature, gate
  stated explicitly in prose). A dedicated error-handling example shows
  matching `SheetsDiffError` variants and `DiagnosticKind::code()` — every
  other example `unwrap()`s for brevity, which this one calls out rather
  than leaving implicit. 7 compiled examples, all `no_run`
  (`#[non_exhaustive]` model types can't be built by struct literal outside
  the crate, so a real, uncalled entry-point call is the only way to get a
  typed value to show field access on); one demonstrated failing
  (`error[E0609]` on a nonexistent field, reverted) to confirm this page —
  not just the migration guide unit 01 covered — is genuinely checked. The
  `serde` JSON example only type-checks on the `serde` and
  `serde+chrono+cli` legs (2 of 5 `test`-job feature combinations, ×2
  platforms) — expected, since `output::json` doesn't exist without the
  feature; it compiles to an empty stub on the other three rather than
  silently going unchecked.

  **Also closes the MSRV doctest gap** flagged reviewing unit 01
  (`.github/workflows/ci.yaml`): the `msrv` job now also runs
  `cargo test --doc --all-features`, as an additional step alongside its
  existing `cargo check` — confirmed locally against the pinned 1.88.0
  toolchain before relying on CI to catch anything: all 19 doctests
  (migration guide + this page + pre-existing) pass identically to stable,
  no MSRV-only failure found.

- **NF-026 met, NF-027 addressed: `docs/src/semantics.md` and
  `docs/src/non-goals.md` (M6).** Both linked from `SUMMARY.md` and the
  docs index.

  **Semantics** (NF-027): one worked example per named scenario — typed
  value change, formula change, sheet rename, inserted row, warning
  handling — each run for real (not merely compiled) against a fixture
  already committed to `tests/fixtures/generated/`, with `assert_eq!` on
  the actual observed output rather than a description of expected output.
  5 examples, all executing, none `no_run` — no new file or dependency was
  needed, since referencing an already-committed corpus fixture by its
  real relative path lets a doctest genuinely run to completion in the
  same sandbox `cargo test` already uses. The inserted-row example states
  its `AlignmentMode` explicitly and runs the *same* fixture pair under
  both `Positional` (default: 12 cells cascade) and `RowSignature` (2
  cells — only the real insertion) to make the contrast a checked number,
  not an assertion in prose. Warning handling runs a fixture producing
  real `Diagnostic` entries alongside a real cell change, showing a
  comparison can succeed while reporting them. Demonstrated one example
  failing at runtime — not just failing to compile — when a deliberately
  wrong expected value was substituted (`assertion left == right failed:
  left: 1, right: 999`), reverted.

  **Non-goals and limitations** (NF-026): non-goals (cell formatting,
  decryption, formula evaluation, writing/merging, non-`.xlsx` formats)
  marked deliberate where they are. Limitations split into three kinds —
  upstream (`CellNumberFormat`, unexposed object categories), deliberate
  deferral (`Deserialize`, `FormatChange`, `WorkbookChange`, and —
  distinguished from the upstream-unavailable group above, since the cause
  is different — hyperlinks/merged-regions/tables/pivot-tables, which
  calamine 0.36 *does* expose but this crate doesn't yet call those APIs
  for), and unreachable-by-construction (`CellValue::Integer`/`Duration`/
  `Unsupported`, `ReadErrorKind::Other`) — reusing M4 unit 01's and M5
  unit 04's established wording rather than restating it differently. The
  resource-limits section links the threat model rather than duplicating
  it, and states M4 unit 04's compatibility consequence directly. An
  eleven-RFC table (not thirteen — see below) names each partially-shipped
  RFC's specific remaining gap in one line, linking the RFC's own Status
  field as the authoritative source. This page has no Rust code blocks —
  it's a reference inventory, not a usage guide, so nothing needed
  harness coverage; the harness inclusion is present for any future block.

  **Five contradictions found assembling the inventory, none fixed here**
  (out of this unit's non-change scope; recorded in the page itself under
  "Corrections found writing this page" and here): RFC-013's and RFC-015's
  Status lines both still describe gaps M4 unit 03 already closed (exit
  code 3; the CLI subprocess test) — stale since 2.4.0. RFC-017's Status
  line still says the migration guide's code blocks are "not compiled or
  verified anywhere" — false since M6 unit 01. RFC-021's Status line still
  says `meta.rs`'s comments "incorrectly claim" `WorkbookMetadataMode`
  works — those comments were removed in M4 unit 01; the underlying gap is
  still real, the false-comment clause is not. And this milestone's own
  README claims "thirteen partially-implemented RFCs" — M5 closed two
  (016, 032) after that was written; the current, re-verified count is
  eleven.

### Documentation

- **All five `DiffMetrics` fields and all three `ReadErrorKind` variants
  now carry doc comments (M6).** `cells_compared` was the only documented
  `DiffMetrics` field (M4 unit 02); the other four had none, and
  `cells_read` is the one that misleads by omission: it counts every
  physically visited cell **including empty ones inside the used range**,
  not cells with content — on `sparse_range` it reads 5200 against
  `cells_compared`'s 2. Re-derived the stated relationship
  (`cells_read >= cells_compared >= diffs_emitted`) against all 19 corpus
  fixtures rather than copying it from a prior review: **0 violations**,
  `sparse_range`'s 5200/2/1 matching exactly. `ReadErrorKind` gained a doc
  comment on every variant: `SheetNotFound` now records the contingency
  M4 unit 03's review established — its exit-code-3 mapping is sound only
  because the CLI has no sheet-selection flag, and a caller matching on
  the variant wouldn't otherwise read that from `main.rs`; `Other` states
  plainly that it cannot currently occur, why (the workbook reader is
  cursor-backed, so sheet reads touch no I/O), and that it's retained as a
  conservative default rather than a live case — reusing M4 unit 01's
  established wording for exactly this shape of finding, rather than
  inventing new phrasing for the same fact. No behaviour, signature, or
  variant change; `cargo doc --all-features` (including with
  `RUSTDOCFLAGS="-D warnings"`) produces no new warnings.

## [2.4.0] - 2026-08-17

**Truth-telling release.** Every change here closes a gap between what this
crate said about itself and what it did. The CLI gained the exit code RFC-013
specified from the start and never emitted; `DiffMetrics.cells_compared` began
counting what its name and its 2.2.3 changelog entry both claimed;
`max_cells_compared` began bounding the resource it names rather than the one
`max_diffs_returned` already bounds; and the threat model stopped promising a
protection that limit was not providing. Source comments describing types that
were never built, and version anchors naming releases that had passed, are gone.

**Two compatibility events, both in `### Changed`** — the CLI exit-code change
and `max_cells_compared`'s enforcement. Neither is a library API break; both
can change what a consumer observes. Read that section before upgrading.

The comparison engine is untouched: no cell, sheet, alignment or diagnostic
result differs from 2.3.0. `DiffMetrics.cells_compared` does differ — it was
wrong — which moved 13 fixture goldens in that field alone.

### Added

- **The fixture corpus grew from 7 to 18 scenarios**, closing every gap
  ranked 1–5 by consequence in RFC-030 Handoff 01's coverage-dimension
  report (RFC-036). Each new scenario carries a dedicated assertion, not
  only a golden — RFC-036 §5.1 defines "covered" as an assertion that would
  fail if the behaviour broke, precisely because a golden alone cannot
  detect having been *born* wrong, which is what happened to the `formula`
  fixture for over a year. New coverage: row/formula origins shifted below
  row 1 (plus the D-04 negative control where the origins coincide);
  `AlignmentMode::RowSignature` and `HeaderColumn`, previously exercised by
  no test at any level; `CellError` comparison and
  `ValueDifferenceKind::ErrorKindChanged`, also previously untested at any
  level; `SheetChange::Moved`, never before distinguished from `Unchanged`
  by any assertion; ordinary serial-based dates in the golden corpus for
  the first time, despite dates being where four M2 defects lived; non-ASCII
  sheet names and cell text; a chart sheet beside a worksheet; a
  physically-present-but-empty leading cell (confirmed not to anchor the
  range origin, matching calamine's read source); and the ISO-datetime
  reachability case promoted from a hand-built test into a durable corpus
  trip-wire. Full matrix and the standing coverage obligation this creates
  for future changes to `normalize.rs`/`compare.rs`/`align.rs`/`diff.rs`:
  [`tests/fixtures/corpus/README.md`](tests/fixtures/corpus/README.md).
  **Correction (M6 Handoff 05, 2026-08-17):** the corpus grew to **19**
  scenarios, not 18 — `ls tests/fixtures/generated | wc -l` returns 19
  today, independently re-derived rather than taken from the finding that
  caught it. Wrong when this entry was written and shipped in 2.4.0, not
  overtaken since; annotated rather than rewritten, per this project's
  convention for a tagged, published entry.
- `examples/gen-fixtures.rs` gained a `patch_xlsx_xml` helper (duplicated
  from `tests/support.rs`, consistent with the generator's existing
  independence from anything under `tests/`) for the two new scenarios
  `rust_xlsxwriter`'s public API cannot produce directly.

No comparison behaviour changed. This is test-corpus and test-infrastructure
work only; `src/` is untouched.

### Changed

- **CLI contract change: exit code 3 for invalid/corrupt input (M4).** RFC-013
  specified this from the start; it was never emitted. `src/main.rs` collapsed
  every non-option, non-comparison-result failure to exit code 2, including
  corrupt input — a caller could not distinguish "this file is not a workbook"
  from "you passed a bad flag." Now: **3** when something about the bytes at
  the given path make them unusable as a workbook (wrong format, corrupt
  internals, or encrypted); **2** narrows to everything else — reaching those
  bytes in the first place (missing file, permissions, a lock held elsewhere),
  caller misconfiguration, a resource limit, or an internal bug. Full mapping
  and reasoning: [`docs/src/migration/v1-to-v2.md`](docs/src/migration/v1-to-v2.md#cli-exit-codes),
  also printed by `sheets-diff --help`.

  **This is a behaviour change to the CLI contract, not a bugfix footnote.**
  A script matching exit code `2` for "something went wrong with the file"
  will now see `3` for the corrupt-input subset of that. It is correct per
  RFC-013 and it is still a compatibility event — this is why the M4 release
  is 2.4.0 rather than 2.3.1. The library is unchanged; only `src/main.rs`
  moved. Covered by five new subprocess tests
  (`tests/cli.rs`) exercising the real binary — no exit code had ever been
  verified by anything before this.

- **Compatibility event: `max_cells_compared` now bounds what it names, and
  a comparison that succeeded before can start returning `LimitExceeded`
  (M4).** The check inside `build_sheet_diff` compared `cell_diffs.len()`
  against the limit — a count that only grows when a coordinate produces a
  diff, so it measured diffs found, not coordinates visited. A workbook with
  millions of populated cells and few differences passed straight through
  regardless of the configured bound; the limit could not do what
  `options.rs`'s own doc comment says the linear limits exist for ("their
  cost scales predictably with input size"). It now counts coordinates
  compared, cumulatively across the whole comparison (matching
  `max_diffs_returned`'s existing cumulative check), before each sheet's
  comparison work begins rather than partway through it.

  **`Limits::hardened()` sets `max_cells_compared: Some(5_000_000)`. Under
  the old enforcement that bounded diffs; under the new one it bounds
  coordinates.** A caller using `hardened()` (or setting this limit
  explicitly) to compare a large workbook with few differences, which
  succeeded in 2.3.0, can now return `LimitExceeded` in 2.4.0 — this is the
  limit finally doing what it was always documented to do, and it is still
  a behaviour change a consumer can be surprised by. `Limits::default()`
  leaves this limit unset, so default-configured callers are unaffected.
  `LimitExceeded { observed, .. }` now reports the coordinate count, not a
  diff count, for this limit.

### Fixed

- **`DiffMetrics.cells_compared` now counts what it claims to (M4).** It
  previously equalled `cells_changed` exactly, always — a dead `filter(...)`
  term in its accumulation formula could never contribute, so every
  compared-but-unchanged coordinate went uncounted. It is now accumulated
  where the comparison actually happens (once per coordinate in the
  aligned/positional coordinate set built in `build_sheet_diff`, regardless
  of whether that coordinate produces a diff), so it is always
  `>= diffs_emitted` rather than always equal to it. **2.2.3's changelog
  entry claiming this was already fixed is true as of this release; it was
  not true when written** (flagged wrong in M2 unit 06's audit; this closes
  that annotation). `cells_read` and `diffs_emitted` were checked and are
  unaffected — both were already counting correctly.

  This changes `DiffMetrics.cells_compared`'s value for any comparison with
  at least one compared-but-unchanged cell — which is the normal case. The
  fixture corpus moved accordingly: 13 goldens changed, each in exactly the
  `cells_compared` field and nothing else.

- **Defensive: an I/O failure while reading a sheet would have reported as a
  corrupt workbook (M4).** **No released version could reach this path, and
  no user was affected** — the workbook reader is `Xlsx<Cursor<Vec<u8>>>`
  (input is fully drained before any parsing begins), so sheet reads touch no
  I/O and `XlsxError::Io` cannot arise at that stage. The fix is forward-
  looking, recorded because the misclassification was real and would have
  become user-visible the moment that stopped being true.

  `classify_read_error`'s catch-all routed every `calamine::XlsxError` other
  than `WorksheetNotFound` to `ReadErrorKind::MalformedSheet`, including
  `XlsxError::Io` — an I/O failure part-way through a read has nothing to do
  with the workbook's own content, and combined with the CLI's exit-code-3
  change (above) it would have told a user their file was corrupt when
  nothing was wrong with it. `XlsxError::Io` now classifies as
  `ReadErrorKind::Other`; `exit_code_for` maps `ReadSheet`'s sub-kinds
  individually rather than wholesale, with `Other` conservatively exiting 2
  rather than 3 — the same default already applied to `OpenErrorKind::Other`.
  **This changes which `ReadErrorKind` variant a given input can produce**
  (a `#[non_exhaustive]` public enum) — existing `match` arms compile
  unchanged since they must already have a catch-all, but the value observed
  for this input class changes.

### Documentation

- **Two false statements removed from source comments (M4).**
  `meta.rs`'s `compare_workbook_metadata` claimed metadata comparison could
  be disabled via a `Ignore` mode and had a `CompareAvailable` default;
  neither exists — `WorkbookMetadataMode` (RFC-021) was never built, the
  function's `_opts` parameter is unused, and metadata comparison always
  runs unconditionally. Comments now say so.
- **Three `CellValue` variants documented as unreachable.** `Integer`,
  `Duration` and `Unsupported` cannot be produced through any `.xlsx` input
  this crate accepts — six of the nine variants are live in practice, and
  nothing in the public documentation previously said so. Each now carries
  a doc comment stating the fact and its cause (RFC-007).
- **Nine stale version anchors dropped from comments and one public error
  message.** `model.rs` and `options.rs` stated several still-true facts as
  if scoped to a past minor version (e.g. "Always empty in v2.0",
  "not available in v2.0") — accurate today, but implying a change that
  never happened by the time a reader reaches them in 2.3.0. Reworded to
  state the fact without the version, including the wording of
  `SheetsDiffError::InvalidOptions`'s message for `FormulaCompareMode`
  variants without an implemented normaliser.

No behaviour changed; these are documentation-only corrections.

## [2.3.0] - 2026-08-16

**Security and integrity release.** Clears two denial-of-service advisories
reachable from untrusted workbook input, bounds the first-party paths that could
exhaust memory or abort the host process, and fixes four defects where the
engine reported "identical" for cells that differ. A threat model now records
what is defended, what is not, and where each control is checked:
[`docs/src/maintainers/threat-model.md`](docs/src/maintainers/threat-model.md).

### Security

- **MSRV raised from 1.85.0 to 1.88.0; `calamine` upgraded from 0.35 to
  0.36.** This is a real compatibility event for consumers on older
  toolchains, called out here rather than as a footnote. The driver is
  security: `calamine` 0.35 pulled in `quick-xml` 0.39.4, which carries
  `RUSTSEC-2026-0194` (quadratic runtime on duplicate-attribute checking) and
  `RUSTSEC-2026-0195` (unbounded namespace-declaration allocation), both
  denial-of-service on XML input and both fixed in `quick-xml` >= 0.41.
  `calamine` 0.36 resolves `quick-xml` to 0.41.0 and `zip` to 8.6.0; neither
  advisory is reachable from the dependency tree after this change.
  Consumers that read `.xlsx` files they did not author — this crate's
  documented threat model — were exposed to both advisories through this
  path. Verified with `cargo audit` before and after: 0.35 shows 3
  vulnerabilities (the two above plus one unrelated, dev-only advisory in
  `crossbeam-epoch` via `criterion`), 0.36 shows only the unrelated one.
  `calamine`'s public API used by this crate (`Data`, `CellErrorType`,
  `XlsxError`, `SheetType`, `SheetVisible`, the `Reader` trait) is
  byte-identical between versions, and the full fixture corpus — all seven
  `expected.json` goldens — is unchanged, confirming the migration alters no
  comparison behaviour.

- **`#![forbid(unsafe_code)]` crate-wide.** The crate's one `unsafe` block
  (`address::col_to_label`'s `String::from_utf8_unchecked`) is replaced with
  the safe `String::from_utf8().expect(..)` — the bytes pushed are always
  ASCII uppercase, so the conversion cannot fail, and nothing is given up by
  going through the safe path.

### Added

- **Resource bounds on superlinear and input-size paths** (RFC-035). Two new
  `Limits` fields, both `Some` by default:
  - `max_alignment_product` (default 25,000,000, empirically measured — see
    RFC-035 §9) bounds the `old_rows × new_rows` row-alignment LCS matrix.
    When exceeded, the affected sheet degrades to positional comparison and
    emits an `alignment_bound_exceeded` diagnostic — it never errors.
  - `max_input_bytes` (default 500 MiB) bounds the input size, checked
    *before* any read begins (`fs::metadata` before `fs::read`, a `Seek` to
    measure length before `read_to_end`, or a length check before the
    internal `to_vec()`). Exceeding it is a hard `LimitExceeded` error, since
    unbounded allocation here happens before any comparison logic can
    observe or report it.

  `Limits::hardened()` now also sets both of the above, plus a preset for
  every other `Limits` dimension, for callers comparing untrusted input.
  New `DiffOptionsBuilder` methods: `max_alignment_product`,
  `max_input_bytes`, `limits`. New diagnostic codes:
  `alignment_bound_exceeded`, `duplicate_alignment_key`. New
  `LimitKind::InputBytes`.

- **`CellDateTime::has_serial: bool`** (D-01, see Fixed below) — distinguishes
  a genuine Excel date serial from the placeholder used when only an ISO
  string is available.

### Changed

- **Comparison output changes for four correctness fixes (D-01 through
  D-04, above).** These are patch-level in the sense that no public type
  signature changed beyond one additive field, but in substance they change
  what a comparison reports: cells the previous release silently reported as
  *identical* — ISO-typed dates/durations with different values, and rows
  affected by the alignment coordinate collision — will now correctly be
  reported as *different*, and a formula previously attached to the wrong
  cell will now attach to the right one. If you persist or diff against
  stored `WorkbookDiff` output from a prior release, expect these cases (if
  present in your data) to change. This is the fix, not a regression — the
  previous behaviour was silent data loss in a diff/merge context.
- **`DiffOptions::default()` now bounds alignment and input size.** Previously
  every `Limits` field defaulted to `None` (unbounded). The two new fields
  above default to `Some` (see Added), so a caller relying on
  `DiffOptions::default()` who compares a workbook pair whose row-alignment
  product or input size exceeds the new defaults will now see the alignment
  degrade to positional (no error) or the input rejected with
  `LimitExceeded` (a new error), where previously it ran unbounded. Opt back
  out with `Limits { max_alignment_product: None, max_input_bytes: None,
  ..Limits::default() }`.

### Fixed

- **ISO-typed date/time and duration values always compared equal (D-01).**
  `Data::DateTimeIso`/`Data::DurationIso` cells (calamine's `t="d"` path) had
  no genuine Excel serial — `serial` was hardcoded `0.0`, `is_1904` hardcoded
  `false` — so **any two ISO-typed values of the same kind compared equal
  regardless of their actual dates**: `2024-01-01T00:00:00` and
  `2099-12-31T23:59:59` were reported identical, as were `PT1H` and `PT99H`.
  In a diff/merge workflow this is a silent data-loss path: a real change is
  shown as "no change." `CellDateTime` gains a `has_serial: bool` field
  distinguishing a genuine serial from the `0.0` placeholder (a legitimate
  date can itself serialise to `0.0`, so the placeholder needed its own
  signal); comparison now uses `iso` when `has_serial` is `false` on both
  sides, and a value with a serial is never silently treated as equal to an
  ISO-only value with no serial. `CellValue::Duration` (always ISO-only in
  practice — see below) now compares via `iso` when present.
- **`is_1904` was hardcoded `false`, so `DateComparePolicy::NormalizeEquivalentDateTimes`
  was dead code (D-02).** The 1900/1904 epoch flag is workbook-level
  (`Xlsx::has_1904_epoch()`), not per-cell; it is now read once when a
  workbook is opened (`OpenedWorkbook::is_1904`) and threaded into every
  cell's `CellDateTime`. A caller who selected
  `NormalizeEquivalentDateTimes` previously got silence, never an error —
  the policy could never actually reconcile two dates across epochs because
  both were always flagged 1900. It now works.
- **Row alignment could silently merge two unrelated cells into one
  coordinate (D-03).** When a row-alignment mode was active, matched and
  removed rows were numbered in the *old* sheet's row space while inserted
  rows were numbered in the *new* sheet's — but both were inserted into the
  same `(row, col)` coordinate set. Whenever an inserted row's new-side
  number numerically coincided with an unrelated matched or removed old-side
  row number (common on any sheet with more than a handful of rows), the set
  silently deduplicated two distinct logical cells into one, and the lookup
  that followed could then compare the wrong pair of cells, or drop the
  inserted row's content entirely. Only reachable under a non-`Positional`
  alignment mode, which is why the fixture corpus never caught it. The
  internal coordinate key now carries which row-numbering space it came
  from, so a numeric coincidence can never merge two different cells.
- **Formula text could attach to the wrong cell (D-04).** `calamine`'s
  formula range and value range are independent `Range`s with their own
  origins — `worksheet_formula`'s range is built only from cells that
  actually carry formula text, so its top-left corner is the first *formula*
  cell, not the first populated cell. The formula lookup applied
  value-range-relative row/column indices directly to the formula range
  (`Range::get`, which is relative to *that* range's own origin), silently
  offsetting or dropping formula text whenever the two origins differed —
  for example, a text label in the first populated row with a formula
  starting further down. Now translates through absolute coordinates
  (`Range::get_value`), which is correct regardless of whether the two
  ranges' origins coincide.
- **Alignment duplicate-key diagnostic was misclassified.** `align.rs`
  reported duplicate row-alignment keys using `DiagnosticKind::UnsupportedCellValue`
  (documented meaning: "a cell value could not be normalised" — not what
  happened) with a message claiming a partial positional fallback that never
  actually occurred (LCS still ran on the full, duplicate-containing
  sequences). Replaced with `DiagnosticKind::DuplicateAlignmentKey` and a
  message that describes what actually happens.
- **Alignment's row-count guard was wired to the wrong limit.** The LCS
  matrix's row-count guard read `Limits::max_cells_compared` — a *cell*-count
  bound — as a *row* bound, and on tripping it silently built a fake
  low-confidence identity mapping with no diagnostic at all. It now reads
  the dedicated `max_alignment_product` bound (see Added, above), checked
  before any mode-specific alignment work, and degrades to the caller's
  existing true-positional path with an explicit diagnostic.
- **`src/objects.rs`'s coverage diagnostic corrected — the 2.2.3
  `cells_compared` claim documented as still wrong, not fixed.** Two
  unrelated corrections, both about claims this project made about itself:
  - The `UnsupportedWorkbookFeature` coverage message (emitted on every
    comparison) said "calamine 0.35 does not expose object content" and
    listed hyperlinks, tables, and pivot tables alongside charts and images
    as uniformly unavailable. Both are now wrong: the version is stale, and
    RFC-035 Handoff 01's spike established that calamine 0.36 *does* expose
    hyperlinks, merged regions, tables, and pivot tables — this crate simply
    does not call those APIs yet. The message now distinguishes "not
    exposed by calamine's API at all" (charts, images, comments, data
    validation, conditional formatting) from "available upstream, not yet
    used by this crate" (hyperlinks, merged regions, tables, pivot tables).
    `DiagnosticKind::code()` is unchanged (`unsupported_workbook_feature`)
    — only the human-readable message moved, which is why this changed all
    seven fixture goldens as a pure string substitution; see the corpus
    guide for what that first-bless lesson was about.
  - The 2.2.3 entry below claims `DiffMetrics.cells_compared` was fixed to
    count all coordinate pairs visited, not just changed cells. Verified at
    `0ba6aeb`: it does not, and never did — `build_sheet_diff` only ever
    pushes a `CellDiff` for a coordinate with an actual value or formula
    change, so the "compared but unchanged" term the accumulator adds is
    always zero. `cells_compared == cells_changed`, silently, since 2.2.3.
    Not fixed here — see the annotated entry below for why — but the claim
    is no longer left standing as true.

### Removed

- **The `parallel` feature is removed** (RFC-025, roadmap decision D2). It never
  compiled: `src/diff.rs` referenced `ExecutionMode::Parallel`, which
  `src/options.rs` never defined, so `cargo build --features parallel` has
  failed since 2.2.0. The design remains sound and RFC-025 stays `accepted/`,
  amended with the corrected rationale and a re-introduction gate. See the
  2.2.0 entry below, which is annotated rather than deleted.

## [2.2.3] - 2026-06-11

### Fixed (audit)

- **Dead code removed:**
  - `OpenedWorkbook::sheet_names()` was never called; removed.
  - `AlignmentModeLabel` enum and `AlignmentSummaryData.mode` field were
    written but never read; removed.
  - `make_renamed_workbook` in `benches/workbook_diff.rs` was unused; removed.
  - Crate-level `#![allow(dead_code)]` removed — no longer needed.
- **Metrics corrected:** `DiffMetrics.cells_read` now reflects the actual cell
  count from `read_sheet_cells` (was `1` per sheet). `DiffMetrics.cells_compared`
  now counts all coordinate pairs visited, not just changed cells.
  **Correction (see Unreleased):** the second half of this entry is wrong. It
  was wrong when written and is still wrong today — `cells_compared` counts
  only changed cells, exactly as before this entry claims to have fixed.
- **`compare` module made `pub(crate)`** — it is internal machinery. The
  `compare_values_pub` test helper is now `#[cfg(test)]` only.
- **Stale doc comments updated:** `WorkbookChange` / `WorkbookObjectChange` /
  `WorkbookDiff` comments no longer reference "v2.0" or "always empty in v2.0";
  they correctly describe the v2.2 state (RFC-021/023 surface through
  `diagnostics`; structured variants reserved for future).
  **Correction (see Unreleased, M4):** this entry is also wrong. `WorkbookChange`'s
  and `WorkbookObjectChange`'s doc comments still read "Always empty in v2.0"
  immediately before M4 unit 01 removed them — the same defect as the
  `cells_compared` entry two bullets above, in the same audit section that
  first named the problem, uncaught until now.
- **`criterion::black_box` deprecation** resolved — switched to
  `std::hint::black_box` throughout `benches/workbook_diff.rs`.

### Added (audit)

- `#[non_exhaustive]` added to all 26 public model types that were missing it
  (RFC-031 compliance).
- `CellDisplay::new()` and `CellSnapshot::new()` constructors — necessary
  because `#[non_exhaustive]` blocks struct literal construction outside the
  crate.
- `DiffOptionsBuilder::number_compare_policy()` builder method.
- Integration tests for `compare_readers` / `compare_readers_with_options`
  (RFC-004, previously untested) and `TypeMismatchPolicy::CompareDisplayString`
  (RFC-010, previously untested).

## [2.2.2] - 2026-06-11

### Changed

- Updated `criterion` from `0.5` to `0.8` (latest).
- Moved `criterion` from `[dependencies]` (optional) to `[dev-dependencies]`
  where it belongs — it is a benchmarking tool and has no place in the
  published dependency tree. The `bench` feature flag is removed; benches
  now compile unconditionally with `cargo build --benches`.
- Fixed two pre-existing bugs in `benches/workbook_diff.rs` that were
  previously hidden behind `required-features = ["bench"]`: a lifetime
  error in `bench_many_sheets` and a stale variable reference in
  `bench_alignment_vs_positional`.

## [2.2.1] - 2026-06-11

Additive response to integration feedback from ForskScope. No breaking changes.

### Added

- `output::view::CellChangeRow` now carries `old_formula: Option<&str>` and
  `new_formula: Option<&str>`, borrowed from the underlying `CellDiff`. GUI
  consumers can render formula changes without reaching past the view layer
  into the raw model.
- `output::view::OwnedCellChangeRow` — a fully owned counterpart to
  `CellChangeRow`, plus `CellChangeRow::to_owned_row()`. Convenience for
  consumers whose model outlives the `WorkbookDiff`.
- `ChangeAnchor` now derives `serde::Serialize` (under the `serde` feature).

### Documentation

- `Cancellation` trait: added an `Arc<AtomicBool>` cancellation example and a
  "Cancellation latency" section documenting that `is_cancelled()` is polled
  once per sheet pair (not mid-sheet).
- `DiagnosticKind::code()`: documented as the stable programmatic surface for
  diagnostics, with a full table of the current code strings.
- `CellDiff`: documented the "one `CellDiff` per address" consumer model and
  confirmed `change_kind()`'s derivation as stable API.
- `compare_paths`: documented that non-UTF-8 paths are fully supported with no
  internal `to_str()`/`unwrap()` on the path.
- `WorkbookDiff`: documented that `summary`, `metrics`, and the per-sheet
  `change` list are cheap to extract so bulky `cell_diffs` can be dropped.

## [2.2.0] - 2026-06-11

### Added

- **RFC-023 — Object / unsupported-feature coverage diagnostics**: every
  comparison emits an `Info`-level `UnsupportedWorkbookFeature` diagnostic
  explaining that charts, images, comments, hyperlinks, tables, pivot tables,
  and data validation are not compared. Non-worksheet sheet types (ChartSheet,
  MacroSheet, VBA) emit a `Warning`. Controlled by `ObjectCompareMode` (default
  `WarnIfPresent`); suppressible via `DiffOptionsBuilder::object_mode(Ignore)`.
- **RFC-024 — `DiffMetrics`**: `WorkbookDiff.metrics` carries `sheets_read`,
  `cells_read`, `cells_compared`, `diffs_emitted`, and `diagnostics_emitted`
  for benchmarking and performance analysis.
- **RFC-025 — Parallel sheet comparison** (`parallel` feature, off by default):
  `ExecutionMode::Parallel` processes sheets in parallel with `rayon`, then
  sorts results by original workbook order to guarantee identical output.
  Enable with `--features parallel`; select via
  `DiffOptionsBuilder::execution_mode(ExecutionMode::Parallel)`.
  **Correction (see Unreleased):** this entry is wrong. The feature never
  compiled — `ExecutionMode::Parallel` did not exist in `src/options.rs` — and
  its only test was gated on the same feature, so it never ran. The feature
  was removed rather than fixed; see RFC-025's amendment for why.
- **RFC-027 — Benchmarks** (`bench` feature): `benches/workbook_diff.rs`
  covers all eight RFC-027 scenarios (small-business, wide, tall, sparse,
  many-sheets, formula, rename, alignment cascade). Run with
  `cargo bench --features bench`.
- **RFC-028 — Fuzz targets** (`fuzz/`): four `cargo-fuzz` targets covering
  `compare_bytes` on arbitrary input, `col_to_label` roundtrip,
  `ComparedRange::union`, and `DiffOptionsBuilder::build`. Corpus seeds in
  `fuzz/corpus/fuzz_open_xlsx_bytes/`. See `fuzz/README.md`.
- **RFC-020 — Display formatting types**: `CellDisplay`, `CellSnapshot`,
  `CellNumberFormat`, `DisplaySource` added to the public model. `CellDisplay`
  carries a deterministic display string, an optional number-format record
  (`None` in calamine 0.35 — reserved for RFC-022), and a `DisplaySource` tag.
  `CellSnapshot` groups a `CellValue`, optional `FormulaText`, and optional
  `CellDisplay` with a `preferred_display()` helper. `CellValue::display_default()`
  is an alias for `display_string()` as per RFC-020 §6.
- **RFC-030 — Extended fixture corpus**: `tests/gen.rs` generates seven scenario
  fixtures (wide_columns, renamed_sheet, typed_values, formula, empty_sheet,
  sparse_range, row_insertion_cascade) into `tests/fixtures/generated/`, each
  with a `scenario.toml` and (with `--features serde`) an `expected.json`
  golden file. `tests/fixtures/corpus/README.md` documents the contribution policy.
- `ComparedRange::union` made `pub` (was `pub(crate)`).
- `DiffOptionsBuilder::object_mode`, `::execution_mode`, `::format_compare`
  builder methods.

## [2.1.0] - 2026-06-11

### Added

- **RFC-011 — Row alignment** (`AlignmentMode::RowKey`, `RowSignature`):
  opt-in row matching by key columns or content signature to reduce
  false-positive cascades after row insertions/deletions.
  `SheetDiff.alignment_summary` is populated when alignment is active.
- **RFC-021 — Workbook metadata diffs**: defined-name additions, removals, and
  target changes are reported as `Info`-severity diagnostics in
  `WorkbookDiff.diagnostics`. Sheet visibility changes are similarly reported.
  Defined-name scope is unavailable in calamine 0.35; a
  `DefinedNameScopeUnknown` diagnostic is attached when names are present.
- **RFC-022 — Format comparison policy**: `FormatCompareMode` enum added to
  `ComparisonOptions`. Selecting anything other than `Ignore` returns
  `SheetsDiffError::InvalidOptions` — calamine 0.35 exposes no cell-style API
  and the policy is honest about that.
- **RFC-029 — GUI view adapters** (`output::view`): `DiffView`, `CellChangeRow`,
  `SheetSummaryRow`, `ChangeAnchor`, `ViewFilter`. Framework-neutral borrowed
  iterators for sheet-tree, flat change-list, and prev/next navigation.
- `DiffOptionsBuilder::build_with_matching` convenience method.
- `FormatCompareMode` re-exported from crate root.

## [2.0.1] - 2026-06-11

### Added

- Expanded integration test corpus covering all RFC-015 fixture categories:
  corrupt inputs, wide-column A1 encoding (A–XFD), typed-value distinctions,
  formula handling, sheet rename/add/remove, empty and sparse ranges, resource
  limits, progress events, cancellation, text output, and JSON output.
- `tests/support.rs` — shared programmatic fixture builders.
- `tests/fixtures/corrupt/not_a_zip.xlsx` — committed corrupt binary fixture.
- `docs/src/migration/v1-to-v2.md` — migration guide (RFC-017): entry points,
  sheet changes, cell value model, duplicate-address policy, errors,
  diagnostics, text output, CLI exit codes, and a v1-style flattening helper.
- `docs/src/SUMMARY.md` and `docs/src/README.md` — mdbook scaffolding.

### Changed

- `compare` module is now `pub` so integration tests can call
  `compare_values_pub` directly; the function is `#[doc(hidden)]`.

## [2.0.0] - 2026-06-11

Complete rewrite.  v2 is a structured, library-first `.xlsx` diff engine.

### Breaking changes from v1

- **New public types**: `WorkbookDiff`, `SheetDiff`, `CellDiff`, `CellValue`
  replace the old `Diff`/`SheetDiff`/`CellDiff` string model.
- **Typed cell values**: `CellValue::Integer`, `Number`, `Bool`, `DateTime`,
  `Duration`, `Error`, `Empty` — no more stringly-typed old/new fields.
- **One `CellDiff` per address**: value and formula changes are subfields
  (`value`, `formula`), not separate entries.
- **Structured errors**: `SheetsDiffError` is `#[non_exhaustive]`; no more
  panics on ordinary bad input.
- **No stdout/stderr writes** from library code.
- Entry points: `compare_paths`, `compare_bytes`, `compare_readers` (and
  `_with_options` variants).

### New features

- Conservative sheet rename detection (`SheetMatchingMode::ExactNameThenConservativeRename`).
- `DiffOptions` grouped tree with builder; `Limits`, `ProgressSink`,
  `Cancellation` hooks.
- `EncryptedWorkbook` error for password-protected files.
- Correct Excel A1 addressing through column `XFD` (column 16 384).
- Deterministic result ordering by sheet index, then `(row, col)`.
- Text and unified-diff output formatters over `WorkbookDiff`.
- Optional `serde` feature: `Serialize` derives on all public model types.

### Migration from v1

See `docs/migration/v1-to-v2.md` (RFC-017 deliverable, to be added).

Quick reference:

| v1 | v2 |
|---|---|
| `Diff::new(old, new)` | `compare_paths(old, new)?` |
| `diff.cell_diffs[i].old` (String) | `diff.sheets[s].cell_diffs[c].value.as_ref().map(|v| v.old.display_string())` |
| `CellDiffKind::Value / Formula` | `CellDiff.value.is_some()` / `.formula.is_some()` |
| panic on bad input | `Err(SheetsDiffError::...)` |
