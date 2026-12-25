use std::process::Command;

fn docslite() -> Command {
    Command::new(env!("CARGO_BIN_EXE_docslite"))
}

#[test]
fn json_to_xml_runs_without_database() {
    let out = docslite()
        .args([
            "json-to-xml",
            r#"{"user":{"name":"Ada","age":36}}"#,
            "--root",
            "user",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("<name>Ada</name>"));
    assert!(stdout.contains("<age>36</age>"));
}

#[test]
fn xml_to_json_and_schema_validate_run_without_database() {
    let out = docslite()
        .args(["xml-to-json", "<user><age>36</age></user>"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains(r#""user""#));
    assert!(stdout.contains(r#""age": 36"#));

    let out = docslite()
        .args([
            "schema-validate",
            r#"{"type":"object","properties":{"age":{"type":"integer","minimum":30}},"required":["age"]}"#,
            r#"{"age":20}"#,
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains(r#""valid": false"#));
    assert!(stdout.contains(r#""path": "/age""#));
}

#[test]
fn database_commands_still_require_db() {
    let out = docslite().args(["collections"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--db <file> is required"));
}
