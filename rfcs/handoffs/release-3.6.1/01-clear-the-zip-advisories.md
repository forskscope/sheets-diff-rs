# Handoff 01 — Clear the zip advisories

**Unit:** release-3.6.1 01. **Added 2026-11-03.** **Scoped by:** the architect.
**Authorised by the owner 2026-11-03.** **Semver: patch.** **The cut is the owner's and mine.**
**Reasoning and the measurements:**
`.git-exclude/decisions/008-four-zip-advisories-and-the-bump-that-clears-them.md`, including its §8
self-review, which corrects an over-claim of mine that this handoff's *Required implementation* 1
exists to settle.

**This unit combines the content and the release preparation**, which the last four releases kept
separate. Deliberate: the content is three manifest lines, the substantive part is the release note,
and **CI is red on `main` now** — splitting it would double the relay cost of a security response.
The four release files still end uncommitted for the cut.

## Why

`cargo deny check` on `main` reports **`advisories FAILED`**. Four RustSec advisories —
`RUSTSEC-2026-0367`, `-0368`, `-0369`, `-0429` — match `zip` **8.6.0**, our own direct dependency,
and `zip` 7.2.0, the dev-only one via `rust_xlsxwriter`. All four say *upgrade to >= 9.0.0*.

**Reachability: none, and this is established, not assumed.** Every advisory concerns
`ZipArchive::extract` or `ZipStreamReader::extract` — writing entries to a filesystem, symlink
targets, SUID bits, Unix permissions. `src/` contains **zero** occurrences of `.extract(`,
`extract_to`, `ZipArchive` or `ZipStreamReader`: this crate reads entries in memory from bytes the
caller holds. **Do not re-derive this.** Record it; see *Required implementation* 5.

RFC-035 §5.7 still requires a bump, an upstream fix, or a documented exception with an expiry —
never silence — and a bump exists.

## The change

| | From | To |
|---|---|---|
| `calamine` (manifest) | `"0.36"` | `"0.38"` |
| `zip` (manifest) | `"8.6"` | `"9"` |
| `rust_xlsxwriter` | 0.95.0 | 0.102.0 — **no manifest edit**, it is already `"0"`; `cargo update` moves it, and its newer release is what drops `zip` 7.2.0 |
| `Cargo.toml` version | 3.6.0 | 3.6.1 |

Measured outcome on that configuration: **one** `zip` in the lock (9.2.2),
`advisories ok, bans ok, licenses ok, sources ok`, `--lib` and `--bins` compile unchanged, MSRV
1.88.0 fine, and **both fuzz corpora replay clean** — `fuzz_open_xlsx_bytes` (10 seeds) and
`fuzz_self_comparison` (13 seeds, `-a`), the latter being the only target that reaches the alignment
invariant.

**It also brings our own merged fix.** `tafia/calamine#729` was merged manually on 2026-10-17 and
shipped in 0.37.0; we have been on 0.36.1 and not using it.

## Required implementation

**1. Fix the two test-support call sites first, then re-verify the goldens. This is the unit's first
item because I told the owner "nothing moves" and that is *not* established for this
configuration.**

`zip` 9 returns a `Result` where 8.6 returned the value, so `entry.name().to_string()` no longer
compiles:

- `tests/support.rs:166`
- `examples/gen-fixtures.rs:184`

**23 test targets fail to compile until these are fixed**, so the goldens are **unverified** on the
shipping configuration. Fix them, run the suite, and **report whether any golden moved.** My
"no golden moved" was measured with `calamine` 0.38 and `zip` **8.6** — a configuration that still
fails `cargo deny` and is not what we ship.

Handle the `Result` rather than unwrap it if the surrounding code gives you somewhere to put the
error; if it does not, an `expect` with a message naming the entry is acceptable in test support.
**Say which you did and why.**

**2. The `versions` gate will fail, with 16 claims across 7 files. Updating that prose is the
unit's work, not an obstacle to it.**

Expected, from my run: `docs/src/non-goals.md` ×3, `docs/src/maintainers/performance.md` ×2,
`README.md` ×2, `docs/src/maintainers/threat-model.md` ×3 (calamine, zip, quick-xml),
`Cargo.toml` ×4, `deny.toml` ×2. The transitive moves are `calamine → zip` 8.6.0 → 9.2.2 and
`calamine → quick-xml` 0.41.0 → 0.42.0.

**Do not edit the site list to pass.** Rule from the gate's own header: a site leaves the list only
as a reviewed decision. If a claim's wording no longer fits after the bump, change the wording.

**3. `deny.toml`'s duplicate-`zip` paragraph is now false, and renumbering it is not enough.**

It explains at length that the `zip` 7.2/8.6 split is unfixable because *"`rust_xlsxwriter` pins 7.2,
`calamine` pins 8.6, we control neither"*, and that `multiple-versions-include-dev` defaulting to
false is what keeps it silent. **After this bump there is one `zip`.** So:

- rewrite that paragraph to describe the state that exists, not the one that did;
- **re-examine whether the `multiple-versions-include-dev` caveat still describes anything.** If no
  duplicate remains, a caveat explaining why a duplicate is silent documents nothing — report what
  you find rather than leaving a paragraph about an absent case.
- **Do not touch the `RUSTSEC-2026-0317` exemption.** The `sheets-diff 1.2.0` dev-dependency is
  unchanged and its three stated conditions still hold.

**4. The `zip` guard comment.** `src/` does not use `zip::` at all — the dependency exists only to
force `default-features = false` on the `zip` that `calamine` pulls, keeping out codecs one of which
fails the licence allowlist. The comment gives the licence reason but reads as though we use the
crate. **Say that it is a guard on calamine's feature selection, not a dependency we call.** One
sentence. Keep the guard: if calamine's features drift, the codecs return and the licence gate fails.

**5. Record the reachability assessment where the next person will find it**, not only in the
CHANGELOG. `docs/src/maintainers/threat-model.md` is the place: four advisories, what they concern,
and that no path of ours extracts. A future reader meeting these ids should not have to redo §8.2 of
decision 008.

**6. Stamp `[Unreleased]` as `[3.6.1]`** with today's date. **Keep `## [Unreleased]` above it**,
empty, zero non-blank characters between — it was removed at 3.5.0's prep and restored on review.

**7. The release note. This is the hard part of the unit and it is a trap in both directions.**

The advisories are **not reachable through this crate**. So:

- call it a **security fix** and a consumer concludes they were vulnerable — they were not;
- say **nothing** and a consumer whose audit gate is red has no idea why to take it.

**Both halves must be in it, explicitly:** *your audit gate goes green, and nothing was exploitable
through this crate.* Name the four advisory ids so a consumer can match them to what their own tool
reported. Say that `zip` moved to 9, `calamine` to 0.38 and `quick-xml` to 0.42 on the transitive
edge, because a consumer with a lockfile will see all three. Say it brings a CFB fix we contributed
upstream. **Do not mention the style API** — see *Non-change scope*.

## Non-change scope

- **Do not commit, tag, push or publish.**
- **Nothing under `src/`.** If the bump requires a library change, stop and report — that would mean
  it is not the patch this unit is scoped as.
- **Do not scope, start or mention RFC-022.** calamine 0.38 exposes a cell-style API and RFC-022's
  blocker is therefore gone. **That is a roadmap decision the owner has deferred until after this
  ships**, and the temptation at a dependency bump is to reach for the API the bump just made
  available. `FormatChange` stays a zero-field placeholder and `CellDiff::format` stays `None`.
- **Do not change the `versions` site list**, `deny.toml`'s advisory exemption, RFC-028's
  `Partially`, or `benches/memory.rs:382`.
- **#694 is still open.** All four things that wait on it stand untouched: the quarantined seed,
  `fuzz_self_comparison`'s absence from the matrix, `fuzz_open_xlsx_bytes` at `-runs=0`, and the
  alignment invariant being unfuzzed in CI. 0.38 does not fix it.
- Do not bump any other dependency opportunistically.

## Required tests

No new tests. **Report the totals**; 3.6.0 measured 462 default / 30 suites and 496 all-features /
31, doctests 53 + 13. A difference is a finding, and after a two-minor dependency move it is the
finding most worth having.

**And replay both fuzz corpora on your final tree**, on copies (rule 002), `-runs=0`:
`fuzz_open_xlsx_bytes` and `fuzz_self_comparison` with `-a`. I ran both on my bumped tree and both
were clean, but my tree could not compile the test targets, so yours is not the same tree.
**The goldens are well-formed workbooks; the corpora are the only adversarial input we have, and
`zip` 9's hardening is about malformed entry names.** That is why this is required rather than
optional.

## Acceptance criteria

1. The two call sites fixed, the suite running, and **whether any golden moved, stated explicitly.**
2. `cargo deny check`: **advisories ok, bans ok, licenses ok, sources ok.**
3. One `zip` version in both lockfiles.
4. The `versions` gate green, with every claim's prose updated and **no site removed**.
5. `deny.toml`'s duplicate paragraph true of the current state, and the `include-dev` caveat
   re-examined with a reported finding either way.
6. The reachability assessment recorded in the threat model.
7. `[3.6.1]` stamped, `[Unreleased]` retained above it.
8. The release note carrying both halves of §7 and the four advisory ids.
9. **`cargo public-api --all-features diff 3.6.0..HEAD` empty.** This is a patch; if anything
   appears, stop.
10. MSRV 1.88.0 confirmed. The 18-command sweep green, rule 003 and `versions` included, one scratch
    dir, deleted. Both fuzz replays clean.
11. **Nothing committed.**

## Prohibited shortcuts

- Do not edit the version-claim site list to get green.
- Do not `#[allow]` anything the bump makes noisy; report it.
- Do not touch `src/`.
- Do not describe the release as fixing a vulnerability in this crate.
- Do not reach for the style API.

## Known risks

**1. The configuration we ship has never had its tests run.** That is *Required implementation* 1 and
it is the single most important item. Two minor versions of a pre-1.0 reader plus a major of `zip`
is a wide move, and the goldens are what would show a reader behaving differently.

**2. `zip` 9's hardening is about malformed names, which goldens cannot reach.** Hence the fuzz
replays. If either corpus crashes, stop: that is a finding about the bump, not a flaky target.

**3. `quick-xml` moves 0.41 → 0.42 transitively**, which the version gate surfaced and which I would
not have thought to look for. It is an XML parser in the path of every workbook we read. Nothing in
our tests targets it directly, so the corpora are again the instrument.

**4. The temptation is RFC-022.** See *Non-change scope*. If you find yourself reading `style.rs`,
you have left this unit.

## Required evidence

Under `.git-exclude/review-request/release-3.6.1-01-clear-the-zip-advisories/evidence/`:

1. The two call-site fixes, and which error-handling choice you made.
2. **The golden state after the fix**, stated plainly.
3. `cargo deny check` before and after.
4. The lockfile diffs, showing one `zip`.
5. The `versions` gate failing before and passing after, with the prose diff.
6. `deny.toml`'s rewritten paragraph and the `include-dev` finding.
7. Test and doctest totals.
8. Both fuzz replays, with the corpus copies created and deleted.
9. `cargo public-api` range diff, empty.
10. The 18-command sweep; scratch dir created and deleted.

## Review request format

`.git-exclude/review-request/release-3.6.1-01-clear-the-zip-advisories/README.md`, with:

- **Whether any golden moved, as the first line.**
- The release note quoted in full — I review those words, because a consumer acts on them and §7 is
  the reason this unit is not routine.
- The totals, and whether they match 3.6.0's.
- What both fuzz replays did.
- Your `include-dev` finding.
- Anything the bump made noisy that you reported rather than silenced.
