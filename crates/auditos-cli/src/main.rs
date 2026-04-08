use std::fs::read;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use auditos_contract::{
    CommandName, Envelope, ErrorCode, ErrorPayload, ValidateIrData, ValidateIrRequest,
};
use auditos_core::validate_ir::{
    ValidateIrBuildError, ValidateIrCmd, ValidateIrReadError, ValidateIrService,
};
use auditos_fs::StdVulnIrReader;
use clap::{Parser, Subcommand};
use serde::Serialize;

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    ValidateIr {
        #[arg(long)]
        request: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Command::ValidateIr { request } => run_validate_ir(&request),
    }
}

fn run_validate_ir(request_selector: &str) -> ExitCode {
    let bytes = match load_request_bytes(request_selector) {
        Ok(bytes) => bytes,
        Err(err) => {
            return emit_error::<ValidateIrData>(
                CommandName::ValidateIr,
                ErrorCode::InvalidRequest,
                format!("failed to load request bytes: {err}"),
                2,
            );
        }
    };

    let request = match serde_json::from_slice::<ValidateIrRequest>(&bytes) {
        Ok(request) => request,
        Err(err) => {
            return emit_error::<ValidateIrData>(
                CommandName::ValidateIr,
                ErrorCode::InvalidRequest,
                format!("failed to parse request JSON: {err}"),
                2,
            );
        }
    };

    let cmd = match ValidateIrCmd::from_request(request) {
        Ok(cmd) => cmd,
        Err(err) => {
            let (code, message, exit_code) = map_build_error(err);
            return emit_error::<ValidateIrData>(CommandName::ValidateIr, code, message, exit_code);
        }
    };

    let service = ValidateIrService::new(StdVulnIrReader);
    let data = match service.run(&cmd) {
        Ok(data) => data,
        Err(err) => {
            let (code, message, exit_code) = map_runtime_error(err);
            return emit_error::<ValidateIrData>(CommandName::ValidateIr, code, message, exit_code);
        }
    };

    let exit_code = if data.valid { 0 } else { 1 };
    emit_response(&Envelope::complete(CommandName::ValidateIr, data), exit_code)
}

fn load_request_bytes(selector: &str) -> io::Result<Vec<u8>> {
    if selector == "@-" {
        let mut bytes = Vec::new();
        io::stdin().read_to_end(&mut bytes)?;
        Ok(bytes)
    } else {
        read(selector)
    }
}

fn map_build_error(err: ValidateIrBuildError) -> (ErrorCode, String, u8) {
    match err {
        ValidateIrBuildError::SchemaVersionMismatch { .. } | ValidateIrBuildError::EmptyPath => {
            (ErrorCode::InvalidRequest, err.to_string(), 2)
        }
    }
}

fn map_runtime_error(err: ValidateIrReadError) -> (ErrorCode, String, u8) {
    match err {
        ValidateIrReadError::NotFound => (ErrorCode::NotFound, err.to_string(), 3),
        ValidateIrReadError::PermissionDenied => (ErrorCode::PermissionDenied, err.to_string(), 5),
        ValidateIrReadError::ReadFailed => (ErrorCode::Internal, err.to_string(), 10),
    }
}

fn emit_error<T: Serialize>(
    command: CommandName,
    code: ErrorCode,
    message: String,
    exit_code: u8,
) -> ExitCode {
    let envelope = Envelope::<T>::error(
        command,
        ErrorPayload {
            code,
            message,
            retryable: false,
        },
    );
    emit_response(&envelope, exit_code)
}

fn emit_response<T: Serialize>(response: &Envelope<T>, exit_code: u8) -> ExitCode {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    serde_json::to_writer_pretty(&mut handle, response).expect("serialize response");
    handle.write_all(b"\n").expect("newline");
    ExitCode::from(exit_code)
}
