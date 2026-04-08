use serde::{Deserialize, Serialize};

use crate::{ErrorPayload, SCHEMA_VERSION, Warning};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandName {
    ValidateIr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Complete,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRecord {
    pub name: String,
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidateIrData {
    pub vuln_ir_path: String,
    pub valid: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<CheckRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope<T> {
    pub schema_version: String,
    pub command: CommandName,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorPayload>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<Warning>,
}

impl<T> Envelope<T> {
    pub fn complete(command: CommandName, data: T) -> Self {
        Self {
            schema_version: SCHEMA_VERSION.to_string(),
            command,
            status: Status::Complete,
            data: Some(data),
            error: None,
            warnings: Vec::new(),
        }
    }

    pub fn error(command: CommandName, error: ErrorPayload) -> Self {
        Self {
            schema_version: SCHEMA_VERSION.to_string(),
            command,
            status: Status::Error,
            data: None,
            error: Some(error),
            warnings: Vec::new(),
        }
    }
}
