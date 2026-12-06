//! Two old sheets claiming the same new sheet made a workbook differ from itself (f133).
//!
//! `match_sheets`'s exact-name phase (`src/matcher.rs`) paired an old sheet with the *first* new
//! sheet of the same name, without checking whether that new sheet was already claimed by an
//! earlier old sheet. Two old sheets sharing a name both matched the same new sheet; the genuine
//! second new sheet of that name was never considered and was reported `Added`, with its (actually
//! identical, on self-comparison) content read as spurious changes. Found by
//! `fuzz_self_comparison`'s oracle (M9 unit 01 / f132) — not a crash, a silent wrong answer.
//!
//! `match_sheets` itself is `pub(crate)`, so the constructed symmetric/asymmetric duplicate-name
//! cases live as unit tests in `src/matcher.rs`, next to the phase they exercise. This file is the
//! public-API-level regression: the exact fixture the fuzzer found, through `compare_bytes`.
//!
//! Release 3.7.0 (calamine 0.39, `RUSTSEC-2026-0628`): calamine 0.39 "may ... now reject a file
//! that it parsed previously" (its own changelog), and the original fuzzer-mutated fixture below
//! is one such file — see `the_old_fixture_is_now_refused_cleanly` below. The regression this file
//! exists to guard still needs a workbook calamine opens, so a second, hand-built fixture
//! (duplicate names reached by patching `xl/workbook.xml`, not by the fuzzer) carries the two
//! original assertions now.

mod support;
use support::{patch_xlsx_xml, wb_sheets};

use sheets_diff::{ReadErrorKind, SheetChange, SheetsDiffError, compare_bytes};

/// `fuzz/corpus/fuzz_self_comparison/self_chart_sheet`'s workbook payload with 3 bytes flipped
/// inside the compressed ZIP data by libFuzzer's coverage-guided mutation. Under calamine 0.38 it
/// still opened and still parsed as 3 sheets (the unmutated fixture has 2, both `Unchanged` on
/// self-comparison), the corruption having blanked more than one sheet's name to `""`. Under
/// calamine 0.39 (release 3.7.0) it no longer opens at all — see
/// `the_old_fixture_is_now_refused_cleanly` below.
const FIXTURE: &str = "tests/fixtures/f133/self-compare-duplicate-names.bin";

/// calamine 0.39 refuses this fixture outright now — a clean `SheetsDiffError`, not a panic — so
/// it can no longer carry the regression's own assertions (below), but it is kept as its own
/// test: a parser-version upgrade silently turning this `MalformedSheet` refusal into a panic, or
/// into a workbook that opens again, would both be worth knowing about.
#[test]
fn the_old_fixture_is_now_refused_cleanly() {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|e| panic!("{FIXTURE}: {e}"));
    match compare_bytes(&bytes, &bytes) {
        Err(SheetsDiffError::ReadSheet { kind, .. }) => {
            assert!(
                matches!(kind, ReadErrorKind::MalformedSheet),
                "expected MalformedSheet, got {kind:?}"
            );
        }
        other => panic!("expected ReadSheet/MalformedSheet, got {other:?}"),
    }
}

/// Two sheets sharing a name, reached the way D-01's `t="d"` cell is: `rust_xlsxwriter` itself
/// refuses a duplicate worksheet name at `save_to_buffer()` time (`XlsxError::SheetnameReused`),
/// so two *distinct* names are built first and `xl/workbook.xml` is patched afterward to make the
/// second collide with the first. The two sheets keep distinct content, so a wrong match (the old
/// bug) reads as real, visible symptoms on self-comparison: a spurious `Added` sheet carrying
/// "second sheet's" content, not merely an internal bookkeeping slip.
fn build_duplicate_sheet_name_fixture() -> Vec<u8> {
    let base = wb_sheets(&[
        ("SheetA", &[(0, 0, "first sheet's own value")]),
        ("SheetB", &[(0, 0, "second sheet's own value")]),
    ]);
    patch_xlsx_xml(&base, "xl/workbook.xml", |xml| {
        let needle = r#"<sheet name="SheetB" sheetId="2" r:id="rId2"/>"#;
        assert!(xml.contains(needle), "unexpected workbook xml: {xml}");
        xml.replacen(
            needle,
            r#"<sheet name="SheetA" sheetId="2" r:id="rId2"/>"#,
            1,
        )
    })
}

#[test]
fn the_fixture_compared_with_itself_reports_zero_cell_diffs() {
    let bytes = build_duplicate_sheet_name_fixture();
    let diff = compare_bytes(&bytes, &bytes).expect("the fixture must open");

    assert_eq!(
        diff.summary.cells_changed, 0,
        "a workbook compared with itself reported {} changed cell(s)",
        diff.summary.cells_changed
    );
    for s in &diff.sheets {
        assert!(
            s.cell_diffs.is_empty(),
            "sheet {:?}: {} cell diff(s) against itself",
            s.old_sheet
                .as_ref()
                .or(s.new_sheet.as_ref())
                .map(|r| &r.name),
            s.cell_diffs.len()
        );
        assert!(
            matches!(s.change, SheetChange::Unchanged),
            "sheet {:?}: change was {:?}, not Unchanged",
            s.old_sheet
                .as_ref()
                .or(s.new_sheet.as_ref())
                .map(|r| &r.name),
            s.change
        );
        assert!(
            !matches!(s.change, SheetChange::Added | SheetChange::Removed),
            "self-comparison must never add or remove a sheet"
        );
    }
}

/// The number of sheets is itself part of the regression: the defect's symptom was one real sheet
/// silently absorbed into a spurious `Added`, so the count moved from 2 to 3.
#[test]
fn the_fixture_has_the_sheet_count_it_should_after_self_comparison() {
    let bytes = build_duplicate_sheet_name_fixture();
    let diff = compare_bytes(&bytes, &bytes).unwrap();
    assert_eq!(
        diff.sheets.len(),
        2,
        "{:?}",
        diff.sheets.iter().map(|s| &s.change).collect::<Vec<_>>()
    );
}
