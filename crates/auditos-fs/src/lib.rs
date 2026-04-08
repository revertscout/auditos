use std::fs::read_to_string;
use std::path::Path;

use auditos_core::validate_ir::{ValidateIrReadError, VulnIrReader};

#[derive(Debug, Default, Clone, Copy)]
pub struct StdVulnIrReader;

impl VulnIrReader for StdVulnIrReader {
    fn read_to_string(&self, path: &Path) -> Result<String, ValidateIrReadError> {
        read_to_string(path).map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => ValidateIrReadError::NotFound,
            std::io::ErrorKind::PermissionDenied => ValidateIrReadError::PermissionDenied,
            _ => ValidateIrReadError::ReadFailed,
        })
    }
}
