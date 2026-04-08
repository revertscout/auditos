pub mod errors;
pub mod requests;
pub mod responses;

pub use errors::{ErrorCode, ErrorPayload, Warning};
pub use requests::ValidateIrRequest;
pub use responses::{CheckRecord, CommandName, Envelope, Status, ValidateIrData};

pub const SCHEMA_VERSION: &str = "auditos.v1";
