use std::path::{Path, PathBuf};

use auditos_contract::{CheckRecord, ValidateIrData, ValidateIrRequest, SCHEMA_VERSION};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidateIrCmd {
    pub vuln_ir_path: PathBuf,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidateIrBuildError {
    #[error("unsupported schema version: expected {expected}, got {got}")]
    SchemaVersionMismatch { expected: &'static str, got: String },

    #[error("vuln_ir_path must be non-empty")]
    EmptyPath,
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum ValidateIrReadError {
    #[error("vuln ir file not found")]
    NotFound,

    #[error("permission denied while reading vuln ir file")]
    PermissionDenied,

    #[error("failed to read vuln ir file")]
    ReadFailed,
}

pub trait VulnIrReader {
    fn read_to_string(&self, path: &Path) -> Result<String, ValidateIrReadError>;
}

#[derive(Debug, Clone)]
pub struct ValidateIrService<R> {
    reader: R,
}

impl<R> ValidateIrService<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }
}

impl<R: VulnIrReader> ValidateIrService<R> {
    pub fn run(&self, cmd: &ValidateIrCmd) -> Result<ValidateIrData, ValidateIrReadError> {
        let raw = self.reader.read_to_string(&cmd.vuln_ir_path)?;
        Ok(validate_ir_content(cmd, &raw))
    }
}

impl ValidateIrCmd {
    pub fn from_request(request: ValidateIrRequest) -> Result<Self, ValidateIrBuildError> {
        if request.schema_version != SCHEMA_VERSION {
            return Err(ValidateIrBuildError::SchemaVersionMismatch {
                expected: SCHEMA_VERSION,
                got: request.schema_version,
            });
        }

        let path = request.vuln_ir_path.trim();
        if path.is_empty() {
            return Err(ValidateIrBuildError::EmptyPath);
        }

        Ok(Self {
            vuln_ir_path: PathBuf::from(path),
        })
    }
}

pub fn validate_ir_content(cmd: &ValidateIrCmd, raw: &str) -> ValidateIrData {
    let mut checks = Vec::new();

    let value: Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(err) => {
            checks.push(CheckRecord {
                name: "json_parse".to_string(),
                ok: false,
                message: format!("failed to parse JSON: {err}"),
            });
            return ValidateIrData {
                vuln_ir_path: cmd.vuln_ir_path.display().to_string(),
                valid: false,
                checks,
            };
        }
    };

    let obj = match value.as_object() {
        Some(obj) => {
            checks.push(CheckRecord {
                name: "root_object".to_string(),
                ok: true,
                message: "top-level JSON value is an object".to_string(),
            });
            obj
        }
        None => {
            checks.push(CheckRecord {
                name: "root_object".to_string(),
                ok: false,
                message: "top-level JSON value must be an object".to_string(),
            });
            return ValidateIrData {
                vuln_ir_path: cmd.vuln_ir_path.display().to_string(),
                valid: false,
                checks,
            };
        }
    };

    for field in [
        "candidate_id",
        "title",
        "broken_property",
        "invariant_class",
        "root_cause",
        "severity_hypothesis",
        "confidence",
        "poc_status",
        "duplicate_risk",
        "known_issue_risk",
    ] {
        checks.push(require_nonempty_string(obj, field));
    }

    for field in ["attack_path", "contracts", "functions", "evidence_refs"] {
        checks.push(require_nonempty_string_array(obj, field));
    }

    for field in ["preconditions", "assumption_set"] {
        checks.push(require_array(obj, field));
    }

    checks.push(require_platform_fit(obj));

    let valid = checks.iter().all(|check| check.ok);

    ValidateIrData {
        vuln_ir_path: cmd.vuln_ir_path.display().to_string(),
        valid,
        checks,
    }
}

fn require_nonempty_string(obj: &serde_json::Map<String, Value>, field: &str) -> CheckRecord {
    match obj.get(field).and_then(Value::as_str).map(str::trim) {
        Some(value) if !value.is_empty() => CheckRecord {
            name: field.to_string(),
            ok: true,
            message: format!("{field} is a non-empty string"),
        },
        _ => CheckRecord {
            name: field.to_string(),
            ok: false,
            message: format!("{field} must be a non-empty string"),
        },
    }
}

fn require_array(obj: &serde_json::Map<String, Value>, field: &str) -> CheckRecord {
    match obj.get(field) {
        Some(Value::Array(_)) => CheckRecord {
            name: field.to_string(),
            ok: true,
            message: format!("{field} is an array"),
        },
        _ => CheckRecord {
            name: field.to_string(),
            ok: false,
            message: format!("{field} must be an array"),
        },
    }
}

fn require_nonempty_string_array(
    obj: &serde_json::Map<String, Value>,
    field: &str,
) -> CheckRecord {
    match obj.get(field) {
        Some(Value::Array(items))
            if !items.is_empty()
                && items
                    .iter()
                    .all(|item| item.as_str().map(str::trim).is_some_and(|s| !s.is_empty())) =>
        {
            CheckRecord {
                name: field.to_string(),
                ok: true,
                message: format!("{field} is a non-empty string array"),
            }
        }
        _ => CheckRecord {
            name: field.to_string(),
            ok: false,
            message: format!("{field} must be a non-empty string array"),
        },
    }
}

fn require_platform_fit(obj: &serde_json::Map<String, Value>) -> CheckRecord {
    let Some(Value::Object(platform_fit)) = obj.get("platform_fit") else {
        return CheckRecord {
            name: "platform_fit".to_string(),
            ok: false,
            message: "platform_fit must be an object with known platform keys".to_string(),
        };
    };

    for key in ["code4rena", "codehawks", "hackenproof"] {
        match platform_fit.get(key).and_then(Value::as_str).map(str::trim) {
            Some(value) if !value.is_empty() => {}
            _ => {
                return CheckRecord {
                    name: "platform_fit".to_string(),
                    ok: false,
                    message: format!("platform_fit.{key} must be a non-empty string"),
                };
            }
        }
    }

    CheckRecord {
        name: "platform_fit".to_string(),
        ok: true,
        message: "platform_fit contains all supported platform keys".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeReader {
        result: Result<String, ValidateIrReadError>,
    }

    impl VulnIrReader for FakeReader {
        fn read_to_string(&self, _path: &Path) -> Result<String, ValidateIrReadError> {
            self.result.clone()
        }
    }

    fn cmd(path: &str) -> ValidateIrCmd {
        ValidateIrCmd {
            vuln_ir_path: PathBuf::from(path),
        }
    }

    #[test]
    fn service_returns_valid_data_for_complete_document() {
        let service = ValidateIrService::new(FakeReader {
            result: Ok(
                r#"{
  "candidate_id": "cand-1",
  "title": "Invariant break",
  "broken_property": "assets can be stolen",
  "invariant_class": "accounting",
  "root_cause": "unchecked debt update",
  "attack_path": ["deposit", "withdraw"],
  "preconditions": [],
  "assumption_set": [],
  "contracts": ["Vault"],
  "functions": ["deposit", "withdraw"],
  "severity_hypothesis": "high",
  "confidence": "high",
  "evidence_refs": ["trace-1"],
  "poc_status": "ready",
  "duplicate_risk": "low",
  "known_issue_risk": "low",
  "platform_fit": {
    "code4rena": "fit",
    "codehawks": "fit",
    "hackenproof": "fit"
  }
}"#
                .to_string(),
            ),
        });

        let result = service.run(&cmd("fixture.json")).expect("service success");

        assert!(result.valid);
        assert!(result.checks.iter().all(|check| check.ok));
    }

    #[test]
    fn service_surfaces_reader_error_without_fs_dependency() {
        let service = ValidateIrService::new(FakeReader {
            result: Err(ValidateIrReadError::NotFound),
        });

        let result = service.run(&cmd("missing.json"));

        assert_eq!(result, Err(ValidateIrReadError::NotFound));
    }
}
