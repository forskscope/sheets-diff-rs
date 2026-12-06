# Threat model

This document exists so that a consumer's decision to re-enable `.xlsx`
comparison — after having disabled it over `RUSTSEC-2026-0194` /
`RUSTSEC-2026-0195` — is informed rather than a leap of faith. It says what
this crate defends against, what it does not, and how each claim is checked.
Path mirrors ForskScope's own consumer-side threat model so the two sit
side by side.

This is not a guarantee. Where a control is partial, this document says so;
a threat model that reads as a guarantee invites reliance the code does not
support, which is worse than no threat model at all.

## Assets

- **Confidentiality of workbook content.** `sheets-diff` never writes
  workbook content anywhere it wasn't asked to (no network, no telemetry,
  no logging of cell values). See [Non-defences](#explicit-non-defences)
  for what this does *not* cover.
- **Availability of the host process.** A workbook must not be able to
  crash, hang, or exhaust memory on the process that calls this crate.
- **Integrity of the diff result** — first-class, not an afterthought. In a
  diff/**merge** workstation, a silently missed difference means a user is
  shown "identical", accepts a merge, and loses data — a data-loss path
  reachable from ordinary input with **no attacker involved**. A false
  negative is therefore an integrity failure, not a quality defect, and is
  treated with the same severity as a crash.

  RFC-035 Handoff 05 fixed four paths where this crate reported "identical"
  for cells that differed:
  - ISO-typed date/time and duration values (`Data::DateTimeIso`/
    `DurationIso`) always compared equal to each other, regardless of their
    actual values — `2024-01-01T00:00:00` and `2099-12-31T23:59:59` were
    reported identical.
  - The 1900/1904 date-epoch flag was hardcoded `false`, so two dates
    recorded under different epochs could be silently misread as different
    when they were the same instant, or vice versa depending on policy.
  - Row alignment could silently merge two unrelated cells into one
    coordinate when an inserted row's number coincided with an unrelated
    matched or removed row's number — reachable on any sheet of ordinary
    size under a non-default alignment mode.
  - Formula text could attach to the wrong cell when calamine's formula
    range and value range had different origins — an ordinary shape (a
    label row above a formula), not an edge case.

  The `formula` fixture is the worked example of how one of these hid in
  plain sight: it existed since RFC-015 to test formula-versus-value
  changes, and its first bless recorded the wrong cell address. It passed
  on every run for years, because a golden only detects *change* — it
  cannot detect having been born wrong. See
  [`tests/fixtures/corpus/README.md`](../../../tests/fixtures/corpus/README.md#a-goldens-first-bless-is-the-one-moment-its-content-is-unreviewed)
  for the lesson in full.

## Trust boundary

**The workbook bytes are untrusted.** Both files passed to any
`compare_*`/`compare_*_with_options` entry point are treated as hostile
input, regardless of source.

**The caller is trusted.** `sheets-diff` defends against a hostile
workbook, not a hostile consumer. `DiffOptions`, callback closures
(`Cancellation`, `ProgressSink`), and the process environment are not
attacker-controlled in this model. If your embedding lets an untrusted
party choose `DiffOptions` or supply a `Cancellation`/progress callback,
that is a boundary this crate does not defend.

## Actors

**Someone who supplies a workbook** — the only actor in scope. Not a
network attacker: `sheets-diff` has no network code path (NF-015) and no
telemetry (NF-016), so there is no remote surface to attack. Not a supply
chain attacker in the dependency-substitution sense either — that is
`deny.toml`'s [sources] gate's job, covered under
[Verification map](#verification-map) below, not a runtime threat this
document's actors model addresses.

## Surfaces

Each surface below has a stated mitigation and a stated residual risk. A
surface with no residual risk line has one implicitly: "whatever the
mitigation doesn't cover."

### The zip container

`.xlsx` is a ZIP archive. **Mitigation:** parsing goes through `calamine`
→ `zip` 9.2.2, `calamine`'s own pinned, `deny.toml`-gated dependency (not
this crate's own zip handling — `sheets-diff` never manipulates ZIP
structure directly). `max_input_bytes` (500 MiB default, `Limits::hardened()`
50 MiB) bounds the compressed input size *before* any byte is read
(`fs::metadata`/`Seek`-measured length/slice length, all checked ahead of
`fs::read`/`read_to_end`/the owning copy). **Residual risk:** a zip bomb
within the size bound (e.g. a small compressed file expanding to a large
one) is bounded by `zip`'s own decompression behaviour, which this crate
does not independently cap. `fuzz_open_xlsx_bytes` exercises arbitrary
byte sequences through this path, including malformed archives, but a fuzz
corpus is not exhaustive.

### XML parsing

`calamine` parses `xl/workbook.xml`, `xl/worksheets/sheetN.xml`, shared
strings, and styles via `quick-xml`. **Mitigation:** `calamine` 0.39
resolves `quick-xml` to 0.42.0, which fixes both `RUSTSEC-2026-0194`
(quadratic runtime on duplicate-attribute checking) and `RUSTSEC-2026-0195`
(unbounded namespace-declaration allocation) — the two advisories that
caused this crate to be disabled in the first place. **Residual risk:**
`sheets-diff` inherits whatever XML-parsing behaviour `quick-xml`/`calamine`
have; a future advisory in that chain is caught by the `deny.toml`
`[advisories]` gate on the next dependency-tree scan, not proactively.

### Normalisation (`src/normalize.rs`)

Converting `calamine::Data` into this crate's public `CellValue`.
**Mitigation:** a single normalisation boundary (RFC-026) — calamine types
never leak into the public API, so a change in calamine's internal
representation cannot silently change public behaviour without going
through this one function. `#![forbid(unsafe_code)]` is in force
crate-wide; the one `unsafe` block this crate ever had
(`String::from_utf8_unchecked` in `address::col_to_label`) is gone.
**Residual risk:** normalisation correctness is only as good as its test
coverage — RFC-035 Handoff 05 found and fixed four cases where it silently
produced a wrong-but-plausible result (see [Assets](#assets) above) via
manual audit, not systematic verification; there is no proof no fifth case
remains.

### Sheet reading (`src/diff.rs`, `read_sheet_cells`)

Turning each worksheet's XML into this crate's sparse `CellMap`.
**Mitigation:** the sheet is *streamed* (`Xlsx::worksheet_cells_reader`)
straight into the sparse map, in two passes — values, then formula text — so
memory follows the **populated cells** rather than the sheet's extent.
`max_cells_read` and the cancellation poll both sit inside the loop that spends
the resource: the bound is evaluated on the running count of **populated cells
retained** *before* each cell is retained, so it fires before the memory it
limits is spent — the same check-before-the-spend pattern as
`max_alignment_product` above — and the poll counts every streamed cell record,
blank or not. (Through 2.6.0 the bound was evaluated on the running *bounding
box* of the populated cells instead; see the 3.0.0 paragraph below.)

**This surface was open in every published version from 2.0.0 through 2.5.0.**
Those versions read each sheet through `Xlsx::worksheet_range` and
`Xlsx::worksheet_formula`. Each returns a *dense* `Range`: rows × columns of the
bounding box of the populated cells (of the formula cells, for the second),
whatever the sheet actually contains. One populated cell far from the rest of the
data sets that box, and every position in it costs one `calamine::Data`,
**32 bytes** (`size_of`, measured 2026-09-24). ForskScope reported that a
5.4 KB workbook with two populated cells **aborted the calling process**. The
fixture in `tests/streaming_read.rs` has that shape — about 5.3 KB, a 200,001 × 101
box of 20,200,101 positions — and on the pre-fix code its peak heap growth
measured **646,536,925–646,536,927 bytes** over two runs (32 bytes a position; the
last digits move with the zip's embedded timestamp). It fits in memory
on a large machine; Excel's own maximum box (1,048,576 × 16,384 positions) would
ask for roughly 550 GB by arithmetic, which was not run. An allocation that large
is an out-of-memory abort, not an error a caller can handle — exactly the failure
the *Availability of the host process* asset names — and the workbook needed
nothing but a populated cell far from the data.

**Fixed (f135, 2026-09-30): the formula-text pass's own diagnostic had no bound, and its guard
did not mean what it was named.** `read_sheet_cells` pushed one `Info` `formula_unavailable` per
numeric cell with no attached formula text, gated on `has_formulas` — set true on `Ok(None)` from
the formula-reading pass, which is **ordinary end of stream, reached by every readable sheet**,
not "this sheet has formulas." A plain numeric workbook, no formula anywhere, measured 20,000 rows
× 10 columns compared with itself: **400,000 diagnostics, a 158.9 MiB JSON result**, from a 666 KiB
input, against 1,870 bytes with the guard's intended behaviour. Unlike the other findings in this
section, the consequence is a resource cost, not a wrong description or a crash — output
proportional to populated cells, unbounded, on by default. Found while scoping M9 unit 04 (not
this section's M9 unit 01 findings above; promoted ahead of the rest of that unit once its scale
was measured). **Closed** by computing the guard from whether the formula pass actually attached a
formula (renamed `sheet_has_formulas`) and by reporting once per sheet per side with a count in the
message, rather than once per numeric cell — measured the genuine formula-bearing case first (a
realistic 1,000-row mixed sheet would have produced 8,000 of these per side, 6.6 MB of JSON, under
the old shape) before choosing that. No public API change; the count is text, not a new
`DiagnosticKind` field, since that field does not exist today and adding one to a currently-unit
variant would itself be a breaking change under `#[non_exhaustive]`.

**Five findings that defeated bounds or the sheet matcher (M9 unit 01, 2026-09-29; four fixed, by
f132, f133 and f134, one open).** The f123 paragraph above is not the only way to reach the
*Availability of the host process* asset, and the third, fourth and fifth findings are not about
availability at all.

**Fixed (f132), and published as [GHSA-w5x2-6474-pqp4](https://github.com/forskscope/sheets-diff-rs/security/advisories/GHSA-w5x2-6474-pqp4) on 2026-09-29: a 512-byte file provoked a single 9,261,285,372-byte allocation.** `Xlsx::new` called
`check_for_password_protected` before returning, which parsed *any* bytes as a CFB (OLE2) container;
a DIFAT-sector-count field from the CFB header reached `Vec::with_capacity` without being checked
against the file's actual size (`calamine` 0.36.1, `cfb.rs:224` → `:260`, from `xlsx/mod.rs:2939`).
Reproduced from the public API before the fix: `compare_bytes` on 512 bytes, `memory allocation of
9261285372 bytes failed`. **Every bound this document credits was upstream of it.** `max_input_bytes`
bounds the *input's* length — 512 bytes passes it trivially — while the allocation's size came from a
field *inside* that input; `max_cells_read` and `max_alignment_product` were never reached, since no
sheet was read. **`Limits::hardened()`, which this document and the README recommend for untrusted
input, did not prevent it** — verified, same abort. It was an abort, not an `Err`, so a caller could
not handle it, and the file was hand-craftable: the fuzzer minimized it to 515 bytes, but nothing
about it required a fuzzer to construct. **Closed at `src/open.rs`**: a `.xlsx` is a ZIP archive, so
anything not beginning with the ZIP magic is declined *before* `calamine` sees it, with a byte-scan
carve-out (never a parse) for a real encrypted `.xlsx`, which is a CFB container by design — an
encrypted workbook, a legacy `.xls` and this crash artifact all begin `d0cf11e0a1b11ae1`, so the
carve-out matters: `EncryptedWorkbook` is unchanged for the first, the other two get the ordinary
not-an-xlsx outcome. Present in every released version through 3.1.0; not introduced by any recent
change, only visible once the fuzz target that was supposed to find it actually reached the code.

**Open: a crafted worksheet panics in any build with debug assertions on** — "attempt to multiply
with overflow" in `get_row_and_optional_column` (`xlsx/mod.rs:2838`), a base-26 column-letter run
with no length bound. In release the multiply wraps and, on the artifact minimized during M9 unit 01,
the sheet then fails to parse and `compare_bytes` returns `Err(sheet is malformed)`. Debug builds are
not an edge case: every downstream `cargo test` is one. **f132's own validation run measured this as
reachable within CI's own fuzzing budget** (`-runs=20000`): 0 of 20 runs on the 11-seed corpus that
excludes the encrypted-workbook seed, 3 of 20 with that seed restored — plausibly because CFB-shaped
bytes give the crossover mutator more structurally distinct material to combine with the other seeds.
Tracked upstream as [calamine#694](https://github.com/tafia/calamine/issues/694) (open since
2026-07-26; [#709](https://github.com/tafia/calamine/issues/709) was closed as its duplicate). We did
not report it — it was already there when we looked.

#### Sheet matching: a second, related defect found while fixing the first

**Fixed (f133): two sheets sharing a name could make a third sheet vanish and reappear as spurious
changes — ours, not `calamine`'s.** Found by `fuzz_self_comparison`'s oracle (zero cell diffs on a
workbook compared with itself), not by a crash: `src/matcher.rs`'s exact-name matching
(`new_sheets.iter().position(|n| n.name == old.name)`) paired each old sheet with the *first* new
sheet of that name, with no check that the new sheet was not already claimed. Two old sheets with the
same name both claimed the same first match; the second new sheet of that name was never considered,
fell into `push_added`, and its real (identical, on self-comparison) content was reported as freshly
added rather than unchanged. Reproduced deterministically from `fuzz_self_comparison`'s own corpus
mutated by 3 bytes inside a compressed ZIP stream — still decodable, corrupting a sheet name to the
empty string on two of three sheets — via the public API alone (`compare_bytes(bytes, bytes)`,
`cells_changed == 3`, ten repeats, identical every time). **This was not a crash: it was a silent
wrong answer**, the category this document and RFC-005 treat as worse than a
visible failure. **Closed** by checking, in the same loop that records a claim, that the new sheet
being considered has not already been claimed — the k-th old sheet of a duplicated name now pairs
with the k-th new sheet of it, and an old sheet that runs out of same-named new sheets to claim falls
through to the later phases like any other unmatched sheet (reported `Removed`, not dropped, not
paired with something unrelated). Reachable only through a corrupted ZIP stream that still
decompresses — not a shape a genuine Excel file produces — but exactly the class RFC-028's fuzzing
exists to find. Committed as `tests/fixtures/f133/self-compare-duplicate-names.bin`, and as its own
fuzz corpus seed, `fuzz/corpus/fuzz_self_comparison/self_duplicate_sheet_names`, so the shape stays
reachable without depending on a fuzzer rediscovering it by corruption. The other two matching phases
(`conservative_rename`, `index_match`) were checked for the same pattern and do not repeat it —
`index_match` already tracks its own claims (`used_new`).

**Fixed (f134): fixing the above exposed a related, distinct — and worse — defect in
`ExactNameThenIndex` mode.** That mode's own post-processing — the `still_unmatched_old`/
`still_unmatched_new` filters that decide what becomes `Added`/`Removed` after `index_match` runs —
checked whether *any* already-matched pair shared the candidate sheet's **name**, not whether it *was*
the candidate. A leftover, genuinely unmatched old sheet whose name happened to coincide with an
unrelated matched pair's name was therefore excluded from `still_unmatched_old` and never reached
`push_removed`: it was silently absent from the result altogether — not `Removed`, not anywhere,
`WorkbookDiff::sheets` shorter by one. **Confirmed symmetric**: the new-side filter carried the
identical bug, probed directly before this fix landed (one old `X`, two new `X`, `ExactNameThenIndex`
→ one pair, the second new sheet absent rather than `Added` — neither side was "only" broken). This
was present before f133 too — and on the **new** side it was not masked at all. Measured at the
released tag 3.1.0: one old `X` against two new `X`, `ExactNameThenIndex`, gives **one pair, the
second new sheet absent**, exactly as it does today before this fix. **That half has shipped**, in
3.1.0 and every earlier release carrying this mode. The **old** side is the half that was masked: a
duplicate old sheet was absorbed into a duplicate pairing by the defect above and never reached this
filter, so f133's fix — correctly leaving an unmatched excess sheet in
`old_remaining`/`new_remaining_refs` — is what made *that* half reachable — reported in f133's own
review request rather than left for someone else to trip over. **Worse than the defect f133 fixed**: a
wrong classification for a sheet still present in the result versus a sheet gone with nothing for a
caller to detect — the strongest form of the silent-wrong-answer class this document and RFC-005 treat
as worse than a visible failure, and indefensible to ship in the same release whose headline is fixing
exactly that category. **Closed** by comparing `SheetRef::index` — the sheet's position within its
own workbook, assigned once via `.enumerate()` over that workbook's own sheet list in `src/open.rs`
and therefore unique within each side, confirmed by reading the field's doc comment and its one
production construction site rather than trusting the name — instead of `name`, in both filters. All
three `SheetMatchingMode`s now agree on the sheet *set* for the same input (two old `X` / one new `X`
→ one matched pair and one `Removed`; the symmetric new-side shape → one matched pair and one `Added`),
differing only in how an unmatched pair is classified, which is the invariant the defect broke and is
now pinned directly as its own test. `index_match` and `conservative_rename` were untouched — the
handoff's own reasoning for why neither could repeat this pattern (`used_new`'s claim-tracking;
respectively, the `(1, 1)` arm has only one candidate) was verified rather than assumed.

**Status and disposition.** The first defect's broken frame was `calamine`'s; the broken promise was
this crate's, because the API that aborted was `sheets_diff::compare_bytes` (RFC-028 §7) — and it was
additionally ours to close without waiting for an upstream release, since `src/open.rs`'s
`open_bytes_inner` was a single choke point. The second defect's frame is also `calamine`'s and stays
open pending upstream (or a decision to guard it here). The third, fourth and fifth are entirely this
crate's own code, all three closed — the fourth (f133) and fifth (f134) in the same release, the
fifth found while fixing the fourth rather than left for a later audit to rediscover.

**On expecting an upstream fix: plan without one.** Checked 2026-09-29. Both `calamine` defects were
already filed by other people before we found them — [#714](https://github.com/tafia/calamine/issues/714)
(2026-08-31, zero replies) and [#694](https://github.com/tafia/calamine/issues/694) (2026-07-26) — so
there was nothing for us to report, and their age is the useful signal. On
[#723](https://github.com/tafia/calamine/issues/723), where an external audit team asked for a private
reporting channel for "multiple distinct root-cause vulnerabilities" in 0.36.1, the maintainer replied
that the project "isn't currently resourced to handle the volume of public vulnerabilities that are
reported", and that "there are enough public issues that need to be fixed first." That is a candid
answer from a maintainer doing unpaid work, not a failure — **but it means a fix on a schedule we
could depend on is not something to assume.** `calamine` 0.36.1 was the newest release on 2026-07-27,
so no published version carries a fix for either.

**And RustSec still has nothing.** It holds one calamine entry, RUSTSEC-2021-0015, unrelated;
`cargo deny check advisories` passes against our tree. **GHSA-w5x2-6474-pqp4 does not change that.**
A repository advisory enters GitHub's Advisory Database, which is what Dependabot reads; `cargo
audit` and `cargo deny` read **RustSec**, and a GHSA does not propagate there — the flow runs the
other way. So as of 2026-09-29 a downstream user on a version below 3.2.0 gets a Dependabot alert
and **no `cargo audit` finding at all**. Reaching the second audience needs a separate submission to
`rustsec/advisory-db`, which is an outward action and the owner's (rule 004). Until then, treat a
quiet `cargo audit` as absence of evidence.
The remaining `calamine` defect is reported in `fuzz/corpus-quarantine/README.md`, along with why
active fuzzing of the corpus/target that reaches it is held back rather than run and accepted as
flaky. The `ExactNameThenIndex` defect above was never part of that quarantine — it was a correctness
defect reachable by construction, not something a fuzz run risked crashing on — and is now closed
(f134) besides.

**How this went unseen for eleven releases** is the part worth keeping. The assurance table below
listed "No panic on arbitrary/malformed input" as *Partially* covered and cited `fuzz_open_xlsx_bytes`
as the evidence. That target split its input at `data.len() / 2`, so no seed could be a valid
workbook, and every run of it since 2.0.0 fuzzed the ZIP-header check and stopped. The row was
accurate about the target existing and wrong about what it tested — the same shape as the "~15 ms"
corrected on 2026-09-29 one section above, and as the `ContentSimilarity` and `cells_read` defects
before it. **A named check is not evidence until something demonstrates it reaches the code it
names.**

**The bound fired after the spend.** `max_cells_read` was checked in a loop over
the finished `Range`, so it ran only after the allocation it exists to prevent,
and the cancellation poll lived in the same loop and could not run first either.
That is the inverse of the pattern this document credits `max_alignment_product`
with, and it means `Limits` could not mitigate the defect: setting
`max_cells_read` changed nothing about the allocation that had already happened.
This surface was not listed in this document at all.

**Fixed in 2.5.1** by the streaming read (PR #28, `7dc12f7`). Every version
published before it — 2.0.0 through 2.5.0, and the 1.x line, which reads the same
way and has no resource limits at all — is affected and unpatched; the remedy
there is to move to 2.5.1.

**Residual risk:** streaming bounds *memory* by the populated cells and *time* by
the cell records streamed. Neither is capped by default — `max_cells_read` is
one of the four linear bounds that default to `None` (see
[The bounds themselves](#the-bounds-themselves-limits)) — so a workbook with a
very large number of populated cells still costs proportional memory and time
unless the caller sets `max_cells_read` or uses `Limits::hardened()`. Styled
blank cell records are skipped before the bound is evaluated: they cost time, not
memory, are not counted by `max_cells_read`, and are limited only by
`max_input_bytes` and by cancellation latency. `DiffMetrics::cells_read` is the
number of populated cells retained, not the number of cell records read.

**Changed in 3.0.0 — what `max_cells_read` bounds, and a case it no longer
refuses.** Through 2.6.0 `DiffMetrics::cells_read` and `Limits::max_cells_read`
were one number, the **area of the bounding box** of each sheet's populated
cells. That was the memory a dense read allocated; once the read streamed
(2.5.1) nothing spent it, so the bound guarded a quantity nobody pays for. Both
now count **populated cells retained**, which is what the cell maps cost. Stated
plainly, because a threat model that quietly drops a case is worse than one that
admits it:

- **The sparse-box workbook that motivated the streaming read — a few kilobytes,
  two populated cells, a 200,001 × 101 box of 20,200,101 positions — is no longer
  refused by `max_cells_read`, including under `Limits::hardened()`**
  (5,000,000 < 20,200,101 before; 2 cells against 5,000,000 now). It is
  acceptable because that workbook now costs memory in proportion to its two
  cells: `tests/streaming_read.rs` measures a peak heap growth of about 0.13 MB
  under `hardened()`, against a 64 MiB budget, where the dense read it replaced
  measured about 646 MB. The refusal it used to get was a refusal of something
  cheap.
- **The change loosens the bound and never tightens it.** A bounding box contains
  every cell in it, so for any sheet the populated count is at most the box area,
  and a workbook refused by the new bound was refused by the old one. No workbook
  that was accepted is newly refused; some that were refused are now accepted.
  (`tests/cells_read.rs` states this and checks it against all 19 corpus
  scenarios.) A workbook with many populated cells in a small box is refused
  exactly as before.
- **What the bound now protects is memory in proportion to retained cells** — the
  quantity a caller comparing untrusted input at scale actually needs capped —
  and it fires mid-sheet, before the cell that would exceed it is retained. It
  does not cap time spent on cell records that carry no value (unchanged, above),
  and the two paths `Limits::hardened()` never covered are unchanged.

### Alignment (`src/align.rs`, `src/diff.rs`)

The optional row-alignment feature (`RowKey`/`RowSignature`
modes) that reduces false-positive cascades after row insertions/deletions.
**Mitigation:** `max_alignment_product` (default 25,000,000, `Limits::hardened()`
same value — this bound was already conservative) caps the `old_rows ×
new_rows` LCS matrix *before* it is allocated. At the bound the table is
`(m+1)(n+1)×4` bytes — 100,040,004, ~95 MiB — and **filling it takes about
0.25 s** (measured 2026-09-29 at 4,900×4,900, product 24.0 M; 0.04 s at
2,000×2,000), with the failure
mode it exists to prevent (~10GB, process-aborting) sitting two size
classes above the bound. Exceeding it degrades to positional comparison
with an `alignment_bound_exceeded` diagnostic — never an error, never a
process abort. The coordinate-space collision defect (D-03) that could
silently merge two unrelated cells is fixed as of Handoff 05. **Residual
risk:** two correctly-computed diffs can still share a *display* address in
rare cases (an inserted row and a matched/removed row's numbers coinciding)
— a labelling ambiguity, not a merged/lost cell; see
[Residual risks](#residual-risks-worth-naming). Positional mode (the
default `AlignmentMode`) does not use this bound at all and has no
alignment-related resource surface.

**The other cost, and what bounds it (f131).** `max_alignment_product` bounds the LCS table and only that. After alignment,
`build_sheet_diff` builds the set of cells to compare, and until f131 it did so by scanning a whole cell map once per matched,
removed or inserted row — O(rows × cells), with **nothing in `Limits` bounding it**: the bound counts `old_rows × new_rows`, so one
row against 40,000 (a product of 40,000, against a default of 25,000,000) took 37 s where `Positional` took 0.13 s, and a sheet
may have 1,048,576 rows. `RowSignature` paid it too. It now reads each row with a range query on the ordered map, so the set costs
O(log n + the row's cells) per row and **O(cells) overall: nothing bounds it, and nothing needs to** beyond what already
bounds the cells that were read (`max_cells_read`, `max_input_bytes`). The same pair takes 154 ms (`Positional` 134 ms) at
40,000 rows and 399 ms at 100,000. The remaining alignment cost is the LCS table, fixed by the bound and stated above. Both
alignment phases poll for cancellation once per row.

**A correction this unit forced, worth keeping.** Until 2026-09-29 the paragraph above said the bound kept "the default's worst
case under ~15ms and ~95MB (RFC-035 §9)". Two things were wrong with it. The citation: RFC-035 §9 contains no such figure — it
contains the *requirement* that the default be justified by measurement. And the time: the measurement it came from
(Handoff 04) timed `vec![vec![0u32; n+1]; m+1]` **allocation**, then touched 2,000 of the 5,001 rows with an XOR to
approximate the fill, and said so. 15 ms was the cost of allocating and zeroing the table; downstream it became the worst case
of the whole phase, which is 17× larger. The memory half was right all along and only lost its unit — 100,040,004 bytes is
~95 MiB, which is also `performance.md`'s "about 100 MB". **The bound's value is unaffected**: 0.25 s at the bound is still
unremarkable, and ~9.5 GB two size classes up is still the failure it exists to prevent, so the curve argument that chose
25,000,000 stands. This is the defect category ForskScope named for us — a marker credited with more than it measured — in a
figure we published, and it survived because every later reader cited the sentence rather than the measurement.

### The bounds themselves (`Limits`)

**Mitigation:** `Limits::default()` bounds the two superlinear/unbounded-by-
construction paths (`max_alignment_product`, `max_input_bytes`); the four
genuinely linear paths (`max_sheets`, `max_cells_read`, `max_cells_compared`,
`max_diffs_returned`) stay unbounded by default, since bounding a path that
scales predictably with input the caller chose to open would break working
code for no safety benefit the caller couldn't have anticipated (RFC-035
§5.1). `Limits::hardened()` sets a concrete value on every dimension for
callers comparing genuinely untrusted input at scale. `max_cells_compared`
specifically bounds **coordinates visited** — the union of both sides'
populated cells per sheet, remapped by alignment when alignment applies —
checked cumulatively across the whole comparison and before each sheet's
comparison work begins, not the number of differences found (that is
`max_diffs_returned`'s separate dimension). **Residual risk:** a
caller who does not call `Limits::hardened()` and does not set the four
linear limits explicitly has no protection against a workbook with an
enormous number of sheets, cells, or diffs — this is the documented,
deliberate trade-off, not an oversight, but it is a real gap for a caller
who assumes `default()` means "safe."

**The CLI inherits this gap and offers no way out of it (M9 unit 06, 2026-10-01).**
`src/main.rs` builds its options with none of the four limits set and exposes
no flag for any of them — `Limits::default()`, unconditionally, for every
invocation. **Measured rather than assumed to be a problem**: a release
binary comparing a realistic ledger-shaped workbook (one id/date/product/
quantity/price/formula-total/note column set, 5% of rows edited) at 10,000 /
100,000 / 500,000 rows (350 KB / 3.5 MB / 17.5 MB per side) shows peak RSS a
roughly constant ~38–46× the combined input size at every point on that 50×
range (28, 264 and 1,308 MiB), and `--format json`'s output a roughly
constant ~0.6× the combined input — both **proportional, not the
disproportion class f135 was**, so the CLI's default behaviour on ordinary
large input is not itself a finding. Peak RSS was, surprisingly, not
measurably higher for `--format json` than for the text renderer at any size,
including a stress shape (the same 500,000-row pair with every row edited,
1,000,000 diffs, a 422 MB JSON result) — the read/compare phase's own memory
(holding both workbooks' cell maps) dominates before serialisation ever runs,
so "the JSON result is built as one `String`" is real but is not, at these
scales, the thing driving peak memory. **What the numbers do say**: the
500,000-row shape above reads 7,000,014 cells — already past
`Limits::hardened()`'s own `max_cells_read` (5,000,000) — and the all-edited
stress shape emits exactly 1,000,000 diffs, `hardened()`'s own
`max_diffs_returned` ceiling. A future CLI flag selecting `hardened()`
wholesale would reject both as if they were hostile, which they are not; this
is not a reason to change `hardened()`'s values (RFC-035's own measurement,
out of this unit's scope) but it is a real cost of the simplest flag shape,
worth weighing against per-flag alternatives when that design question is
decided.

## Explicit non-defences

Said plainly, because the failure mode of a threat model is overclaiming:

- **No sandboxing.** `sheets-diff` runs in the caller's process with the
  caller's privileges. It relies entirely on Rust memory safety
  (`#![forbid(unsafe_code)]`) and its own logic being correct — there is no
  process isolation, no seccomp filter, no capability restriction.
- **No defence against a malicious caller.** See
  [Trust boundary](#trust-boundary) — `DiffOptions`, callbacks, and the
  environment are trusted inputs, not modelled as attacker-controlled.
- **No guarantee for arbitrarily large input, without `Limits::hardened()`.**
  See [The bounds themselves](#the-bounds-themselves-limits).
- **No macro, formula, or external-link execution** (NF-017). Formula
  *text* is compared as a string; it is never evaluated. There is no code
  path that executes anything a workbook contains.
- **No attempt at Excel-complete semantics.** Object categories this crate
  does not compare, and why, are documented in `src/objects.rs`'s coverage
  diagnostic (emitted on every comparison) — see that module's doc comment
  for the current split between "not exposed by calamine's API at all"
  (charts, images, comments, data validation, conditional formatting, cell
  styles/number formats) and "available upstream, not yet used by this
  crate" (hyperlinks, merged regions, tables, pivot tables).
- **No path-leakage guarantee beyond what is tested** (NF-018 is SHOULD, not
  MUST). Results and errors carry a `display_name` derived from the path's file
  name, not the full path; byte and reader inputs carry none. That is checked by
  `tests/source_path_privacy.rs` (five tests), and only for what those tests
  assert: for path inputs, `display_name` is exactly the file name and the parent
  directory appears nowhere in the `Debug` output of the `WorkbookDiff` or in
  either text renderer; a non-UTF-8 file name yields `None` without a panic (Unix
  only); the `Display` string of an open error on a nested missing path does not
  contain the directory; byte and reader inputs have no `display_name`. **Not
  asserted:** the `Debug` output of an error, and the `source()` chain the CLI
  prints. Run by hand on one missing file in a nested directory, that chain read
  `I/O error: No such file or directory (os error 2)`, with no path in it — an
  observation, not a tested property.

## Verification map

| Control | Machine-checked? | Where |
|---|---|---|
| No `RUSTSEC-*` advisory reachable | Yes | `deny.toml` `[advisories]`, CI `deps` job |
| No network-capable crate in the dependency tree (NF-015) | Yes | `deny.toml` `[bans]` — 17 explicitly denied crates (`reqwest`, `hyper`, `tokio`, …), CI `deps` job |
| Dependency versions come only from crates.io | Yes | `deny.toml` `[sources]` (`unknown-registry`/`unknown-git` denied), CI `deps` job |
| License compliance | Yes | `deny.toml` `[licenses]` allowlist, CI `deps` job |
| No `unsafe` code | Yes | `#![forbid(unsafe_code)]` in `src/lib.rs` — a compile error, not a lint |
| No panic on arbitrary/malformed input | Partially (2026-09-29) | One of the two inputs that used to abort or panic through `compare_bytes` is fixed (f132); the other is still open (`calamine` #694) — both are under *Sheet reading*, above. Until M9 unit 01 the evidence cited here was `fuzz_open_xlsx_bytes`, which **had never executed a line past the ZIP-header check**: its corpus could not reach the reader, so this row was backed by a target that fuzzed the archive opener and nothing else. **Read what that evidence is now, because it is weaker than it looks:** `fuzz_open_xlsx_bytes` runs in CI at **`-runs=0`** — it replays the committed corpus and does not mutate — so this row is currently backed by a fixed set of inputs, not by a search. The other three targets (`fuzz_addr_roundtrip`, `fuzz_range_merge`, `fuzz_diff_options_builder`) still mutate at `-runs=20000`; they do test what they claim, and they do not touch workbook parsing. Mutating runs of the reader, the quarantined seed and the `fuzz_self_comparison` target all wait on #694, because a mutating run reaches that panic often enough to make the job fail on unrelated commits; see `fuzz/corpus-quarantine/README.md` |
| Full feature-combination matrix builds and tests | Yes | CI `test` job — 5 feature combinations × 2 OSes |
| MSRV floor is real, not merely declared | Yes | CI `msrv` job — builds at the pinned toolchain, asserts the resolved version matches |
| Comparison output does not silently drift | Yes | The fixture corpus (`tests/fixtures/generated/*/expected.json`) — CI `tree` job additionally asserts the test suite itself never dirties the working tree |
| Resource bounds actually bound (§5.1–5.4) | Partially | Unit tests assert degrade-not-error and the measured default (RFC-035 §9); there is no continuous benchmark asserting the *measured* costs stay within the stated envelope over time |
| A sheet read allocates in proportion to its populated cells, and its bound and cancellation poll fire before the spend | Yes | `tests/streaming_read.rs` — peak heap from a counting allocator against a 64 MiB budget, on a fixture where the pre-fix dense read measured about 646.5 million bytes (roughly ten times the budget); it also asserts the bound fires mid-sheet (`observed == max + 1`, peak a fraction of the whole read) and that `Limits::hardened()` accepts that fixture within the budget |
| `cells_read` / `max_cells_read` count populated cells, and the bound is never stricter than the 2.6.0 box-area bound | Yes | `tests/cells_read.rs` — an independent count by `calamine` over all 19 corpus scenarios, the dense control, both directions of the limit, cumulative counting, the repeated-address case, and `cells_read >= cells_compared` |
| Each cancellation poll (sheet pair, value read, formula read, compare loop) can actually cancel | Partially | `tests/integration.rs::cancellation_observed_during_{read,compare}_phase`, plus `tests/streaming_read.rs`. Each test was shown to fail when only its own poll is removed — demonstrated by hand on 2026-09-24, one poll at a time; no CI job repeats the removal, so a future test edit could lose that property unnoticed |
| Normalisation/alignment/formula-attachment correctness | No dedicated ongoing check beyond the fixture corpus | The four Handoff 05 defects were found by manual audit, not by an automated property; a fifth of the same shape would only be caught if it happens to move a golden or fail a hand-written test. **A fifth was found (f132, 2026-09-29), by the self-comparison fuzz target rather than by audit, and fixed (f133)**: `src/matcher.rs`'s exact-name matching could pair two old sheets to the same new sheet when their names collided, silently dropping a third sheet's real content and reporting it as spurious `Added` changes instead — see *Sheet matching* below. A **sixth, related and worse defect surfaced while fixing the fifth and was fixed in the same release (f134)**: a name collision with an unrelated matched pair could make a genuinely unmatched sheet vanish from the result with no diagnostic at all — same section |
| Comparison never accesses the network (NF-015) | Indirectly | Enforced structurally (no networking dependency can enter the tree, per the `[bans]` row above) rather than by a runtime sandbox or a dedicated test that observes zero syscalls |

A control with "Partially"/"No"/"Indirectly" in the second column is not a
finding to fix reflexively — some of these (a continuous fuzzing campaign,
a runtime syscall sandbox) are a different order of engineering investment
than this crate currently makes. The point of this table is that a reader
can tell the difference between "checked on every commit" and "checked
once, by a person, and trusted to stay true."

## Residual risks worth naming

All surfaced during M2; none currently fixed.

- **`CellValue::Duration` is unreachable through `.xlsx`.** Calamine's
  `Data::DurationIso` — the only source of `CellValue::Duration` — is
  produced exclusively by calamine's `.ods` reader; the `.xlsx` cell reader
  has no code path that constructs it. Since `sheets-diff` opens only
  `.xlsx`, this variant, its normalisation arm, and its comparison arm are
  presently dead code for every input this crate accepts (RFC-035 Handoff
  05 §6). The fix that exists is correct for if this path ever becomes
  reachable; it is not reachable today.
- **Two correctly-computed diffs can share a display address.** The
  D-03 fix (Handoff 05) resolved the coordinate-space collision that could
  *silently merge or misattribute* two cells. It kept the existing
  addressing convention (matched/removed rows report at their old-sheet row
  number, inserted rows at their new-sheet row number), so a numeric
  coincidence between the two can still produce two distinct, individually
  correct `CellDiff` entries with the same `.address`. This is a labelling
  ambiguity a consumer's UI disambiguates with `CellDiff::row_placement`, which says
  which row each sheet numbers the change in (`CellChangeKind` cannot: it says only
  whether a value was added, removed or modified), not a lost or wrong comparison.
- **The bytes-input path owns a copy where it could borrow.** `open_bytes`
  turns a borrowed `impl AsRef<[u8]>` into an owned `Vec<u8>` via `to_vec()`
  before handing it to the `Cursor`-based reader (RFC-035 Handoff 04
  review §3). Eliminating it would need `Xlsx<Cursor<&[u8]>>` and a lifetime
  parameter on the internal `OpenedWorkbook` type — a real refactor with API
  reach, not a line change — and was never in scope for M2.

  **Corrected 2026-08-17 (M7 Handoff 01).** This entry previously said the copy
  was *"doubling peak memory."* That was inferred from reading the code and is
  wrong: measured, `compare_bytes` peaks **2.6–4.8% above `compare_paths`** at
  10,000 cells and up. The raw input bytes do roughly double, but they are only
  2.4–2.6% of peak — peak is dominated by the ~450 B/cell normalised
  representation both entry points build identically (re-checked M9 unit 03,
  2026-10-01: current figure 427–431 B/cell, same conclusion — see
  `performance.md`'s provenance note on the same table). Among costs we control, the
  largest was `cell_map_to_align`'s clone of every `CellValue` (+33% of peak, paid
  only by non-`Positional` alignment modes). **That clone no longer exists:** M7
  Handoff 04 (2.5.0) deleted it.

  > **Corrected M9 unit 00 (2026-09-26).** This said "the re-measured delta is
  > 0.0%", which was **false, and is not the same claim as the clone being
  > gone.** The re-measurement keyed `RowKey` on `columns: vec![0]`; key columns
  > are **1-based**, so no row had a key and the LCS ran on two empty sequences —
  > a delta of zero for an alignment that did not happen. The clone's deletion is
  > real and the +33% is gone. **What replaced it is the LCS table, which is
  > quadratic in rows and is near 100 MB at the default `max_alignment_product`.**
  > Non-`Positional` alignment is not free. `tests/memory_relationships.rs` now
  > holds the relationship, and fails if the alignment does not actually run.

  Method and full figures: [performance.md](./performance.md).

## Advisory-response policy

What happens when a `RUSTSEC` advisory lands in this crate's dependency
tree, per RFC-035 §5.7:

1. **The `deny.toml` `[advisories]` gate failing the build is the trigger.**
   There is no manual watch process, no scheduled review — the CI `deps`
   job fails on the next commit or scheduled run that resolves an affected
   version, and that failure is the notification.
2. **Assess reachability from untrusted workbook input** — this crate's
   trust boundary (see above). An advisory in a codec `sheets-diff` never
   exercises against untrusted bytes is a different priority than one in
   the zip/XML parsing path itself.
3. **If reachable, respond with one of:** a dependency version bump; an
   upstream fix contributed if none exists yet; or a documented, expiry-dated
   exception in `deny.toml`'s `[advisories.ignore]` — never silence by
   deleting or weakening the gate. An empty `ignore` list is the default
   and the goal; an entry in it is a decision made once, expires, and gets
   re-decided, not a permanent accommodation.
4. **Notify known consumers.** A downstream consumer running a fail-closed
   posture (as ForskScope did) pays a higher cost for staying silent than
   this project does for speaking up — a consumer who doesn't hear about a
   fix stays disabled longer than necessary; one who doesn't hear about a
   new advisory stays exposed.

### Advisories assessed and found unreachable

**`RUSTSEC-2026-0367`, `-0368`, `-0369` and `-0429`** (all four against `zip`, assessed 2026-11-03, cleared by the
3.6.1 bump to `zip` 9). They concern `ZipArchive::extract` and `ZipStreamReader::extract`, which write archive entries
to a filesystem: preserved SUID/SGID bits, symlinks whose targets escape the destination, Unix permissions applied
through symlinks, and a process abort on a symlink entry with a large declared size.

**Not reachable through this crate, and checked rather than assumed:** `src/` contains no occurrence of `.extract(`,
`extract_to`, `ZipArchive`, `ZipStreamReader` or `zip::`. This crate never writes an archive entry anywhere; `calamine`
reads entries into memory from bytes the caller holds, and nothing in that path extracts to a filesystem. The `zip`
dependency in `Cargo.toml` is a guard on `calamine`'s feature selection and is never called. The bump was still
required, because RFC-035 §5.7 asks for a bump, an upstream fix or a documented exception and never silence. A future
reader who meets these ids should not need to redo this assessment; if `src/` ever gains an extraction path, they must.

**`RUSTSEC-2026-0628`** (against `calamine`, issued 2026-11-24, CVSS 7.5, availability only; cleared by the 3.7.0
bump to `calamine` 0.39.0). Calamine before 0.39.0 can be made to panic or exhaust memory by crafted `.xls`, `.xlsb`
and `.ods` files; the advisory's own text names the defects as being in the BIFF, XLSB and ODS record parsers.

**Not called by this crate's code (a search of `src/`):** it contains no occurrence of `Xls::new`,
`Xlsb::new`, `Ods::new` or `open_workbook_auto` — it opens workbooks only through `calamine::Xlsx` (`src/open.rs`),
so the BIFF/XLSB/ODS record parsers the advisory names are never called. (One `#[cfg(test)]`-only helper in
`src/formula_refs/tests.rs` calls `open_workbook_auto` against this crate's own generated fixtures, to replay
formulas for an unrelated test; it never compiles into the shipped library or binary and never sees untrusted
input, so it does not change this.)

One path through `Xlsx::new` itself is worth naming rather than skipping past: `check_for_password_protected`
(the encrypted-workbook check, on every open) opens the input as an OLE compound file via the external `cfb`
crate — new to calamine's dependency tree in 0.39.0, replacing an in-tree module of the same name 0.38.0 carried —
to look for an `EncryptedPackage` stream. **As far as the advisory's text and calamine's 0.39 diff show, this is not
where its defects are:** the advisory names the BIFF/XLSB/ODS *record* parsers, and `check_for_password_protected`
calls only `cfb`'s container-level `CompoundFile::open`/`.exists`, never a record parse. `src/xls.rs` (the BIFF
reader this crate never calls) uses the same external `cfb` crate for its own OLE navigation, so the crate is
shared infrastructure between a path this project does reach and one it doesn't — but sharing a dependency is not
sharing a defect, and nothing in the advisory's text or calamine's changelog names `cfb` itself. Whether `cfb`'s own
`CompoundFile::open` has a defect of its own is a question about `cfb`, which this project does not audit any more
than it audits calamine; **if that turns out to matter, it is not something this assessment can tell**, and it is
recorded here as a gap rather than papered over.

### Advisories accepted with a documented exception

**`RUSTSEC-2026-0543`** (against `chrono`, "chrono is unmaintained"; 3.6.1's CI was green on
2026-11-02, so this is new since then). Informational, not a vulnerability — RustSec lists no
patched version to move to. **What this crate calls in `chrono`, and on what input:**
`normalize_cell_value` (`src/normalize.rs`), under the optional `chrono` feature only, calls
`chrono::Duration::num_seconds` and `chrono::NaiveDateTime::format` on the value calamine's
`ExcelDateTime::as_duration`/`as_datetime` already computed — **a date/time serial read from the
file, never a string.** Reachability is otherwise the same as everywhere else in this crate:
`chrono` and `cli` (which enables it) are both optional, neither is a default feature, and
nothing downstream of calamine's own conversion sees raw bytes.

**Response: a documented, temporary exception** (RFC-035 §5.7), not a bump (none exists) and not
a replacement — swapping `chrono` for an alternative is its own design decision, out of scope for
a dependency-advisory unit. `deny.toml`'s `[advisories.ignore]` carries it, with a date:
**expires 2027-03-06.** As that file's own comment says, nothing in `deny.toml` or in CI enforces
that date yet; it is where a reader (or a future CI check, if one is added) finds when this is
due for re-assessment, not a claim that anything currently stops it from going stale.

### Why this policy exists

`RUSTSEC-2026-0194` and `RUSTSEC-2026-0195` sat in this crate's dependency
tree (via `calamine` 0.35 → `quick-xml` 0.39.4) for two months before this
project acted on them. Nobody here noticed first — **the consumer's own
`cargo audit` gate caught it**, and their response was to disable `.xlsx`
comparison entirely rather than trust an unpatched dependency. `deny.toml`'s
`[advisories]` gate (RFC-035 Handoff 03) exists so that the next one is
visible here on the day it lands, not discovered by a consumer's gate two
months later.
