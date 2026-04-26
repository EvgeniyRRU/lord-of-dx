use assert_cmd::Command;
use std::fs;

const DISABLE_REGISTRY_ENRICHMENT_ENV: &str = "LORD_OF_DX_DISABLE_REGISTRY_ENRICHMENT";

#[test]
fn mixed_project_writes_one_combined_xml_bom() {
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

    let output = temp.path().join("bom.xml");
    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path")
        .arg(temp.path())
        .arg("--output")
        .arg(&output)
        .arg("--format")
        .arg("xml")
        .env(DISABLE_REGISTRY_ENRICHMENT_ENV, "1");

    cmd.assert().success();

    let content = fs::read_to_string(output).unwrap();
    assert!(content.contains("<name>rake</name>"));
    assert!(content.contains("<purl>pkg:gem/rake@13.0.6</purl>"));
    assert!(content.contains("<name>lodash</name>"));
    assert!(content.contains("<purl>pkg:npm/lodash@4.17.21</purl>"));
}
