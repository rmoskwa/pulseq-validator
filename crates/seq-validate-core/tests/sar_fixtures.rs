//! Real-fixture regression for the SAR proxy (`hardware.rf_sar`): the three
//! graded PROPELLER fixtures against the ge-premier profile. Two are
//! scanner-measured console rejections (113.4 % and 149.5 %), one is a
//! prediction (~81 %, not yet scanner-tested); the check must report
//! warn/warn/pass with percentages tracking the console readings, or the
//! energy integral / windowing / calibration has drifted off the console.
//! Calibration derivation: docs/adr/0001-sar-proxy-calibrated-b1rms-budget-warn-only.md.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

use seq_validate_core::checks::run_all;
use seq_validate_core::{CheckCtx, CheckResult, Profile, Sequence, Status};

/// Reported SAR percentages must sit within this many percentage points of the
/// console reading. The calibration budget is the mean of the two measured
/// anchors (0.50 % apart), so each fixture lands well inside ±3.
const TOL_PCT_POINTS: f64 = 3.0;

fn rf_sar(fixture: &str) -> CheckResult {
    let path = format!("{}/../../fixtures/{fixture}", env!("CARGO_MANIFEST_DIR"));
    let seq = Sequence::from_file(&path).unwrap_or_else(|e| panic!("parse {fixture}: {e}"));
    let profile = Profile::by_name("ge-premier").expect("bundled profile");
    run_all(&CheckCtx {
        seq: &seq,
        profile: Some(&profile),
    })
    .into_iter()
    .find(|r| r.id == "hardware.rf_sar")
    .expect("hardware.rf_sar result")
}

fn pct(r: &CheckResult) -> f64 {
    r.measured.as_ref().unwrap()["pct_of_budget"]
        .as_f64()
        .unwrap()
}

#[test]
fn measured_rejection_at_113_pct_warns_and_tracks_the_console() {
    let r = rf_sar("propeller-fse-axial.seq");
    assert_eq!(r.status, Status::Warn, "{}", r.message);
    let p = pct(&r);
    assert!(
        (p - 113.4).abs() < TOL_PCT_POINTS,
        "console read 113.4%, proxy reports {p:.1}%"
    );
}

#[test]
fn measured_rejection_at_149_pct_warns_and_tracks_the_console() {
    let r = rf_sar("propeller-t2-brain-sar149.seq");
    assert_eq!(r.status, Status::Warn, "{}", r.message);
    let p = pct(&r);
    assert!(
        (p - 149.5).abs() < TOL_PCT_POINTS,
        "console read 149.5%, proxy reports {p:.1}%"
    );
}

#[test]
fn predicted_81_pct_build_passes() {
    // Predicted ~81 % — never scanner-tested; if it ever runs on a Premier,
    // its console reading is the first out-of-sample test of the calibration.
    let r = rf_sar("propeller-t2-brain.seq");
    assert_eq!(r.status, Status::Pass, "{}", r.message);
    let p = pct(&r);
    assert!(
        (75.0..90.0).contains(&p),
        "predicted ~81%, proxy reports {p:.1}%"
    );
}

#[test]
fn the_two_measured_fixtures_imply_the_same_budget_within_one_percent() {
    // Internal consistency of the two-point calibration: solving each measured
    // console reading for the B1+rms at which it would read 100 % must give the
    // same budget. If this drifts, the energy integral or windowing changed
    // shape relative to the console's own SAR model.
    let b1 = |fixture: &str, console_pct: f64| {
        let r = rf_sar(fixture);
        let b1rms = r.measured.as_ref().unwrap()["worst_b1rms_ut"]
            .as_f64()
            .unwrap();
        b1rms / (console_pct / 100.0).sqrt()
    };
    let a = b1("propeller-fse-axial.seq", 113.4);
    let b = b1("propeller-t2-brain-sar149.seq", 149.5);
    assert!(
        (a - b).abs() / a < 0.01,
        "implied 100% budgets disagree: {a:.4} vs {b:.4} µT"
    );
}
