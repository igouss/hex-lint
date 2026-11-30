mod common;

use std::process::Output;

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn explain_driving_kit_prints_the_contract() {
    let out: Output = common::run_outside_a_workspace(&["explain", "driving-kit"]);
    let text: String = stdout(&out);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    assert!(
        text.contains("hex-lint — role `driving-kit`"),
        "explain must name the role: {text}"
    );
    assert!(
        text.contains("May depend on: "),
        "explain must print the allowed set: {text}"
    );
}

#[test]
fn explain_driving_kit_offers_no_context_exemption() {
    let out: Output = common::run_outside_a_workspace(&["explain", "driving-kit"]);
    let text: String = stdout(&out);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    assert!(
        !text.contains("Context isolation:") && !text.contains("is exempt"),
        "a kit is judged on the context axis like any crate: {text}"
    );
}

#[test]
fn explain_driven_kit_prints_the_contract() {
    let out: Output = common::run_outside_a_workspace(&["explain", "driven-kit"]);
    let text: String = stdout(&out);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    assert!(
        text.contains("hex-lint — role `driven-kit`"),
        "explain must name the role: {text}"
    );
    assert!(
        text.contains("May depend on: "),
        "explain must print the allowed set: {text}"
    );
}

#[test]
fn explain_driven_kit_offers_no_context_exemption() {
    let out: Output = common::run_outside_a_workspace(&["explain", "driven-kit"]);
    let text: String = stdout(&out);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    assert!(
        !text.contains("Context isolation:") && !text.contains("is exempt"),
        "a kit is judged on the context axis like any crate: {text}"
    );
}

#[test]
fn capabilities_lists_both_kits_in_the_matrix() {
    let out: Output = common::run_outside_a_workspace(&["--capabilities"]);
    let doc: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("--capabilities emits JSON");
    let consumers: Vec<&str> = doc["matrix"]
        .as_array()
        .expect("matrix is an array")
        .iter()
        .map(|row: &serde_json::Value| row["consumer_role"].as_str().expect("a string"))
        .filter(|role: &&str| role.ends_with("-kit"))
        .collect();
    assert_eq!(consumers, vec!["driven-kit", "driving-kit"]);
}

#[test]
fn a_driving_adapter_on_a_driving_kit_passes() {
    let out: Output = common::run("kit_driving_adapter_on_driving_kit", &[]);
    assert!(
        out.status.success(),
        "a driving adapter shares machinery through its kit; stderr: {}",
        stderr(&out)
    );
    assert!(
        stdout(&out).contains("hex-lint: clean (2 workspace packages"),
        "stdout: {}",
        stdout(&out)
    );
}

#[test]
fn a_driven_adapter_on_a_driven_kit_passes() {
    let out: Output = common::run("kit_driven_adapter_on_driven_kit", &[]);
    assert!(
        out.status.success(),
        "a driven adapter shares machinery through its kit; stderr: {}",
        stderr(&out)
    );
    assert!(
        stdout(&out).contains("hex-lint: clean (2 workspace packages"),
        "stdout: {}",
        stdout(&out)
    );
}

#[test]
fn a_driving_adapter_on_a_driven_kit_fails_naming_the_edge() {
    let out: Output = common::run("kit_driving_adapter_on_driven_kit", &[]);
    let err: String = stderr(&out);
    assert!(!out.status.success(), "stderr: {err}");
    assert!(
        err.contains("http (driving-adapter) -> store-kit (driven-kit): forbidden"),
        "expected the offending edge: {err}"
    );
    assert!(
        !err.contains("unknown role"),
        "both role tags must parse: {err}"
    );
}

#[test]
fn domain_on_a_driving_kit_fails_naming_the_edge() {
    let out: Output = common::run("kit_domain_on_driving_kit", &[]);
    let err: String = stderr(&out);
    assert!(!out.status.success(), "stderr: {err}");
    assert!(
        err.contains("core (domain) -> http-kit (driving-kit): forbidden"),
        "expected the offending edge: {err}"
    );
    assert!(
        !err.contains("unknown role"),
        "both role tags must parse: {err}"
    );
}

#[test]
fn a_usecase_on_a_driven_kit_fails_naming_the_edge() {
    let out: Output = common::run("kit_usecase_on_driven_kit", &[]);
    let err: String = stderr(&out);
    assert!(!out.status.success(), "stderr: {err}");
    assert!(
        err.contains("app (usecase) -> store-kit (driven-kit): forbidden"),
        "expected the offending edge: {err}"
    );
    assert!(
        !err.contains("unknown role"),
        "both role tags must parse: {err}"
    );
}

#[test]
fn infra_on_a_driving_kit_fails_naming_the_edge() {
    let out: Output = common::run("kit_infra_on_driving_kit", &[]);
    let err: String = stderr(&out);
    assert!(!out.status.success(), "stderr: {err}");
    assert!(
        err.contains("runtime (infra) -> http-kit (driving-kit): forbidden"),
        "expected the offending edge: {err}"
    );
    assert!(
        !err.contains("unknown role"),
        "both role tags must parse: {err}"
    );
}

#[test]
fn a_driving_kit_on_a_driving_adapter_fails_naming_the_edge() {
    let out: Output = common::run("kit_driving_kit_on_driving_adapter", &[]);
    let err: String = stderr(&out);
    assert!(!out.status.success(), "stderr: {err}");
    assert!(
        err.contains("http-kit (driving-kit) -> http (driving-adapter): forbidden"),
        "expected the offending edge: {err}"
    );
    assert!(
        !err.contains("unknown role"),
        "both role tags must parse: {err}"
    );
}

#[test]
fn a_driven_kit_on_a_usecase_fails_naming_the_edge() {
    let out: Output = common::run("kit_driven_kit_on_usecase", &[]);
    let err: String = stderr(&out);
    assert!(!out.status.success(), "stderr: {err}");
    assert!(
        err.contains("store-kit (driven-kit) -> app (usecase): forbidden"),
        "expected the offending edge: {err}"
    );
    assert!(
        !err.contains("unknown role"),
        "both role tags must parse: {err}"
    );
}
