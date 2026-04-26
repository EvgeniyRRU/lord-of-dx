use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

const DISABLE_REGISTRY_ENRICHMENT_ENV: &str = "LORD_OF_DX_DISABLE_REGISTRY_ENRICHMENT";

#[test]
fn fails_when_no_supported_lockfiles_exist() {
    let temp = tempfile::tempdir().unwrap();

    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path")
        .arg(temp.path())
        .env(DISABLE_REGISTRY_ENRICHMENT_ENV, "1");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("no supported lockfiles found"));
}

#[test]
fn writes_json_bom_for_multiple_lockfiles() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("Gemfile.lock"),
        "GEM\n  remote: https://rubygems.org/\n  specs:\n    rake (13.0.6)\n\nPLATFORMS\n  ruby\n",
    )
    .unwrap();
    fs::write(
        temp.path().join("package-lock.json"),
        r#"{"lockfileVersion":3,"packages":{"":{"name":"demo","version":"1.0.0"},"node_modules/lodash":{"version":"4.17.21"}}}"#,
    )
    .unwrap();

    let output = temp.path().join("bom.json");
    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path")
        .arg(temp.path())
        .arg("--output")
        .arg(&output)
        .arg("--format")
        .arg("json")
        .env(DISABLE_REGISTRY_ENRICHMENT_ENV, "1");

    cmd.assert().success();

    let content = fs::read_to_string(output).unwrap();
    assert!(content.contains(r#""purl": "pkg:gem/rake@13.0.6""#));
    assert!(content.contains(r#""purl": "pkg:npm/lodash@4.17.21""#));
}

#[test]
fn writes_empty_bom_when_supported_lockfile_has_no_components() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("package-lock.json"),
        r#"{"lockfileVersion":3,"packages":{"":{"name":"demo","version":"1.0.0"}}}"#,
    )
    .unwrap();

    let output = temp.path().join("bom.json");
    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path")
        .arg(temp.path())
        .arg("--output")
        .arg(&output)
        .arg("--format")
        .arg("json")
        .env(DISABLE_REGISTRY_ENRICHMENT_ENV, "1");

    cmd.assert().success();

    let content = fs::read_to_string(output).unwrap();
    assert!(content.contains(r#""components": []"#));
}
