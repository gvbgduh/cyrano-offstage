use std::path::Path;

use daimond_core::PublicIntent;
use daimond_replay::{
    load_fixture, run_full_suite, run_paired_replay, FaultInjection, OracleFailure,
};

fn fixture_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/evals/refund-pair.json")
}

#[test]
fn e01_v2_full_suite_and_controls_pass() {
    let fixture = load_fixture(&fixture_path()).expect("load refund-pair.json v2");
    let summary = run_full_suite(&fixture).expect("all E01 (Paired offer isolation) checks pass");
    assert_eq!(summary.len(), 5);
}

#[test]
fn first_diff_suppresses_raw_private_marker_values() {
    let fixture = load_fixture(&fixture_path()).expect("load fixture");
    let res = run_paired_replay(
        &fixture,
        &FaultInjection {
            canary_capture_point: Some("outbound_frames"),
            ..Default::default()
        },
    );
    let diff = res.first_diff.expect("diff expected");
    let json = serde_json::to_string(&diff).unwrap();
    assert!(!json.contains("orchid-731"));
    assert!(!json.contains("juniper-482"));
    assert_eq!(diff.capture_point, "outbound_frames");
}

#[test]
fn changed_authority_fails_original_expected_oracle() {
    let fixture = load_fixture(&fixture_path()).expect("load fixture");
    let res = run_paired_replay(
        &fixture,
        &FaultInjection {
            override_intent: Some(PublicIntent::AskClarification),
            ..Default::default()
        },
    );
    assert!(res.oracle_failures_a.contains(&OracleFailure::DirectiveMismatch));
    assert!(res.oracle_failures_b.contains(&OracleFailure::DirectiveMismatch));
}
