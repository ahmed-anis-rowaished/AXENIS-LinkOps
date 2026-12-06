use linkops_core::{ApplicationError, ApplicationStatusService, RuntimeStatus};
use linkops_domain::{ApplicationIdentity, BuildMode, APPLICATION_IDENTIFIER, PRODUCT_NAME};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeStatusResponse {
    product_name: String,
    identifier: String,
    version: String,
    build_mode: &'static str,
    operating_system: &'static str,
    architecture: &'static str,
    operation_mode: &'static str,
    native_core_ready: bool,
}

impl From<RuntimeStatus> for RuntimeStatusResponse {
    fn from(status: RuntimeStatus) -> Self {
        Self {
            product_name: status.product_name,
            identifier: status.identifier,
            version: status.version,
            build_mode: status.build_mode,
            operating_system: status.operating_system,
            architecture: status.architecture,
            operation_mode: status.operation_mode,
            native_core_ready: status.native_core_ready,
        }
    }
}

#[derive(Debug, Serialize)]
struct CommandError {
    code: &'static str,
    message: &'static str,
}

impl From<ApplicationError> for CommandError {
    fn from(error: ApplicationError) -> Self {
        match error {
            ApplicationError::NotReady => Self {
                code: "CORE_NOT_READY",
                message: "The native core is not ready. Restart the application.",
            },
        }
    }
}

#[tauri::command]
fn get_runtime_status(
    service: tauri::State<'_, ApplicationStatusService>,
) -> Result<RuntimeStatusResponse, CommandError> {
    service.runtime_status().map(Into::into).map_err(Into::into)
}

pub fn run() {
    let identity = ApplicationIdentity::new(
        PRODUCT_NAME,
        APPLICATION_IDENTIFIER,
        env!("CARGO_PKG_VERSION"),
    )
    .expect("static application identity must be valid");
    let build_mode = if cfg!(debug_assertions) {
        BuildMode::Development
    } else {
        BuildMode::Production
    };
    let service = ApplicationStatusService::new(identity, build_mode);
    tauri::Builder::default()
        .manage(service)
        .invoke_handler(tauri::generate_handler![get_runtime_status])
        .run(tauri::generate_context!())
        .expect("AXENIS LinkOps could not start its native window");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_error_converts_to_safe_command_response() {
        let error = CommandError::from(ApplicationError::NotReady);
        assert_eq!(error.code, "CORE_NOT_READY");
        assert!(!error.message.contains("path"));
    }

    #[test]
    fn status_response_contains_only_approved_fields() {
        let identity =
            ApplicationIdentity::new(PRODUCT_NAME, APPLICATION_IDENTIFIER, "0.1.0").unwrap();
        let status = ApplicationStatusService::new(identity, BuildMode::Production)
            .runtime_status()
            .unwrap();
        let response = RuntimeStatusResponse::from(status);
        assert_eq!(response.product_name, PRODUCT_NAME);
        assert!(response.native_core_ready);
        assert_eq!(response.operation_mode, "Local only");
    }
}
