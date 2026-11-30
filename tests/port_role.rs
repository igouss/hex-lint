mod common;

use std::process::Output;

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_crate_tagged_port_passes() {
    let out: Output = common::run("port_role", &[]);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
}

#[test]
fn a_crate_tagged_port_draws_no_warning() {
    let out: Output = common::run("port_role", &[]);
    let err: String = stderr(&out);
    assert!(!err.contains("deprecated"), "stderr: {err}");
}

#[test]
fn a_crate_tagged_with_the_deprecated_alias_passes() {
    let out: Output = common::run("deprecated_port_alias", &[]);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
}

#[test]
fn the_deprecated_alias_warns_naming_the_crate() {
    let out: Output = common::run("deprecated_port_alias", &[]);
    let err: String = stderr(&out);
    assert!(
        err.contains(
            "hex-lint: warning: legacy-ports: role `port-and-adapter` is deprecated; use `port`\n"
        ),
        "stderr: {err}"
    );
}

#[test]
fn the_deprecated_alias_warns_once() {
    let out: Output = common::run("deprecated_port_alias", &[]);
    let err: String = stderr(&out);
    assert_eq!(err.matches("is deprecated").count(), 1, "stderr: {err}");
}

#[test]
fn the_unknown_role_message_lists_port() {
    let out: Output = common::run("unknown_role", &[]);
    let err: String = stderr(&out);
    assert!(
        err.contains(", usecase, port, driven-kit, "),
        "stderr: {err}"
    );
}

#[test]
fn the_unknown_role_message_omits_the_deprecated_alias() {
    let out: Output = common::run("unknown_role", &[]);
    let err: String = stderr(&out);
    assert!(!err.contains("port-and-adapter"), "stderr: {err}");
}
