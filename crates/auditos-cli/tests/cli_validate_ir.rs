use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Deserializer, Value};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let mut path = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before epoch")
            .as_nanos();
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        path.push(format!("auditos-cli-{}-{nanos}-{seq}", process::id()));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_auditos(args: &[&str], stdin_bytes: Option<&[u8]>) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_auditos"))
        .args(args)
        .stdin(if stdin_bytes.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn auditos");

    if let Some(bytes) = stdin_bytes {
        child
            .stdin
            .take()
            .expect("stdin pipe")
            .write_all(bytes)
            .expect("write request");
    }

    let output = child.wait_with_output().expect("wait for output");
    (
        output.status.code().expect("exit code"),
        String::from_utf8(output.stdout).expect("stdout utf-8"),
        String::from_utf8(output.stderr).expect("stderr utf-8"),
    )
}

fn parse_single_json_response(stdout: &str) -> Value {
    let mut stream = Deserializer::from_str(stdout).into_iter::<Value>();
    let value = stream
        .next()
        .expect("json response present")
        .expect("valid json response");
    assert!(stream.next().is_none(), "stdout must contain exactly one JSON value");
    value
}

#[test]
fn validate_ir_cli_wrong_schema_version_is_invalid_request() {
    let request = r#"{
  "schema_version": "auditos.v0",
  "vuln_ir_path": "missing.json"
}"#;

    let (exit_code, stdout, stderr) =
        run_auditos(&["validate-ir", "--request", "@-"], Some(request.as_bytes()));
    let json = parse_single_json_response(&stdout);

    assert_eq!(exit_code, 2);
    assert!(stderr.is_empty());
    assert_eq!(json["command"], "validate_ir");
    assert_eq!(json["status"], "error");
    assert_eq!(json["error"]["code"], "INVALID_REQUEST");
}

#[test]
fn validate_ir_cli_missing_target_file_is_not_found() {
    let temp = TempDir::new();
    let missing = temp.path().join("missing.json");
    let request = format!(
        r#"{{
  "schema_version": "auditos.v1",
  "vuln_ir_path": "{}"
}}"#,
        missing.display()
    );

    let (exit_code, stdout, stderr) =
        run_auditos(&["validate-ir", "--request", "@-"], Some(request.as_bytes()));
    let json = parse_single_json_response(&stdout);

    assert_eq!(exit_code, 3);
    assert!(stderr.is_empty());
    assert_eq!(json["status"], "error");
    assert_eq!(json["error"]["code"], "NOT_FOUND");
}

#[test]
fn validate_ir_cli_invalid_json_returns_complete_invalid() {
    let temp = TempDir::new();
    let path = temp.path().join("broken.json");
    fs::write(&path, b"{ invalid").expect("write broken json");

    let request = format!(
        r#"{{
  "schema_version": "auditos.v1",
  "vuln_ir_path": "{}"
}}"#,
        path.display()
    );

    let (exit_code, stdout, stderr) =
        run_auditos(&["validate-ir", "--request", "@-"], Some(request.as_bytes()));
    let json = parse_single_json_response(&stdout);

    assert_eq!(exit_code, 1);
    assert!(stderr.is_empty());
    assert_eq!(json["status"], "complete");
    assert_eq!(json["data"]["valid"], false);
    assert_eq!(json["data"]["checks"][0]["name"], "json_parse");
}

#[test]
fn validate_ir_cli_missing_required_field_returns_complete_invalid() {
    let temp = TempDir::new();
    let path = temp.path().join("partial.json");
    fs::write(
        &path,
        r#"{
  "candidate_id": "x",
  "title": "bad",
  "broken_property": "something breaks",
  "invariant_class": "accounting",
  "root_cause": "bad logic",
  "attack_path": ["a"],
  "preconditions": [],
  "assumption_set": [],
  "contracts": ["Vault"],
  "functions": ["deposit"],
  "severity_hypothesis": "medium",
  "confidence": "medium",
  "poc_status": "planned",
  "duplicate_risk": "low",
  "known_issue_risk": "low",
  "platform_fit": {
    "code4rena": "fit",
    "codehawks": "fit",
    "hackenproof": "fit"
  }
}"#,
    )
    .expect("write partial json");

    let request = format!(
        r#"{{
  "schema_version": "auditos.v1",
  "vuln_ir_path": "{}"
}}"#,
        path.display()
    );

    let (exit_code, stdout, stderr) =
        run_auditos(&["validate-ir", "--request", "@-"], Some(request.as_bytes()));
    let json = parse_single_json_response(&stdout);

    assert_eq!(exit_code, 1);
    assert!(stderr.is_empty());
    assert_eq!(json["status"], "complete");
    assert_eq!(json["data"]["valid"], false);
    let checks = json["data"]["checks"].as_array().expect("checks array");
    assert!(checks.iter().any(|item| item["name"] == "evidence_refs" && item["ok"] == false));
}

#[test]
fn validate_ir_cli_valid_example_returns_complete_valid() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../base_skeleton/examples/vuln_ir.example.json");
    let request = format!(
        r#"{{
  "schema_version": "auditos.v1",
  "vuln_ir_path": "{}"
}}"#,
        fixture.display()
    );

    let (exit_code, stdout, stderr) =
        run_auditos(&["validate-ir", "--request", "@-"], Some(request.as_bytes()));
    let json = parse_single_json_response(&stdout);

    assert_eq!(exit_code, 0);
    assert!(stderr.is_empty());
    assert_eq!(json["status"], "complete");
    assert_eq!(json["data"]["valid"], true);
}
