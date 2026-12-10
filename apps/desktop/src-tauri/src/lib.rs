use linkops_core::{ApplicationError, ApplicationStatusService, RuntimeStatus};
use linkops_domain::{ApplicationIdentity, BuildMode, APPLICATION_IDENTIFIER, PRODUCT_NAME};
use serde::Serialize;
use std::sync::{Arc, RwLock};
use tauri::Manager;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalStorageStatus {
    database_state: &'static str,
    schema_version: Option<i64>,
    workspace_initialized: bool,
    operator_initialized: bool,
    vault_state: &'static str,
    error_code: Option<&'static str>,
}

struct LocalServices {
    status: LocalStorageStatus,
    _storage: Option<linkops_storage::Storage>,
    _vault: Option<linkops_security::FileVault>,
}
type SharedLocalServices = Arc<RwLock<LocalServices>>;

#[tauri::command]
fn get_local_storage_status(state: tauri::State<'_, SharedLocalServices>) -> LocalStorageStatus {
    use linkops_security::CredentialVault;
    let current = state.read().expect("storage state lock poisoned");
    let mut status = current.status.clone();
    if status.vault_state == "ready"
        && current
            ._vault
            .as_ref()
            .is_none_or(|vault| !vault.available())
    {
        status.vault_state = "unavailable";
        status.error_code = Some("VAULT_UNAVAILABLE");
    }
    status
}

async fn initialize_local_storage(root: std::path::PathBuf, state: SharedLocalServices) {
    use linkops_security::{
        operator_identity_reference, protect_directory, protect_file, verify_file, FileVault,
    };
    let result = async {
        protect_directory(&root).map_err(|_| "STORAGE_PERMISSIONS")?;
        let data = root.join("data");
        let vault_path = root.join("vault");
        protect_directory(&data).map_err(|_| "STORAGE_PERMISSIONS")?;
        let identity = operator_identity_reference(&root).map_err(|_| "OPERATOR_UNAVAILABLE")?;
        let vault = FileVault::open(&vault_path).map_err(|_| "VAULT_UNAVAILABLE")?;
        let db_path = data.join("linkops.sqlite3");
        let existing = db_path.exists();
        if existing {
            verify_file(&db_path).map_err(|_| "STORAGE_PERMISSIONS")?;
        }
        let owner_path = data.join("owner.lock");
        if owner_path.exists() {
            verify_file(&owner_path).map_err(|_| "STORAGE_PERMISSIONS")?;
        } else {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&owner_path)
                .map_err(|_| "STORAGE_BUSY")?;
            protect_file(&owner_path).map_err(|_| "STORAGE_PERMISSIONS")?;
        }
        for name in ["linkops.sqlite3-wal", "linkops.sqlite3-shm"] {
            let path = data.join(name);
            if path.exists() {
                verify_file(&path).map_err(|_| "STORAGE_PERMISSIONS")?;
            }
        }
        let storage = linkops_storage::Storage::open(&data)
            .await
            .map_err(|error| match error {
                linkops_storage::StorageError::Busy => "STORAGE_BUSY",
                linkops_storage::StorageError::IncompatibleSchema => "SCHEMA_INCOMPATIBLE",
                linkops_storage::StorageError::Integrity => "INTEGRITY_FAILED",
                linkops_storage::StorageError::Migration => "MIGRATION_FAILED",
                _ => "STORAGE_UNAVAILABLE",
            })?;
        if !existing {
            protect_file(&db_path).map_err(|_| "STORAGE_PERMISSIONS")?;
        }
        for name in ["linkops.sqlite3-wal", "linkops.sqlite3-shm"] {
            let path = data.join(name);
            if path.exists() {
                protect_file(&path).map_err(|_| "STORAGE_PERMISSIONS")?;
            }
        }
        let bootstrap = storage
            .bootstrap(&identity.to_string())
            .await
            .map_err(|_| "INITIALIZATION_FAILED")?;
        storage
            .reconcile_credentials(
                &vault,
                &bootstrap.installation_id,
                &bootstrap.workspace_id,
                &bootstrap.operator_id,
            )
            .await
            .map_err(|_| "VAULT_RECONCILIATION_FAILED")?;
        Ok::<_, &'static str>((storage, vault, bootstrap.schema_version))
    }
    .await;
    let mut current = state.write().expect("storage state lock poisoned");
    match result {
        Ok((storage, vault, version)) => {
            current.status = LocalStorageStatus {
                database_state: "ready",
                schema_version: Some(version),
                workspace_initialized: true,
                operator_initialized: true,
                vault_state: "ready",
                error_code: None,
            };
            current._storage = Some(storage);
            current._vault = Some(vault);
        }
        Err(code) => {
            let database_state = match code {
                "STORAGE_BUSY" => "busy",
                "SCHEMA_INCOMPATIBLE" => "incompatible_schema",
                "INTEGRITY_FAILED" => "integrity_failed",
                "MIGRATION_FAILED" => "migration_failed",
                "STORAGE_PERMISSIONS" => "permission_denied",
                _ => "unavailable",
            };
            current.status = LocalStorageStatus {
                database_state,
                schema_version: None,
                workspace_initialized: false,
                operator_initialized: false,
                vault_state: "unavailable",
                error_code: Some(code),
            }
        }
    }
}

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
    let local: SharedLocalServices = Arc::new(RwLock::new(LocalServices {
        status: LocalStorageStatus {
            database_state: "initializing",
            schema_version: None,
            workspace_initialized: false,
            operator_initialized: false,
            vault_state: "initializing",
            error_code: None,
        },
        _storage: None,
        _vault: None,
    }));
    tauri::Builder::default()
        .manage(service)
        .manage(local.clone())
        .setup(move |app| {
            let mut root = app.path().app_local_data_dir()?;
            let local_base = app.path().local_data_dir()?;
            if !root.starts_with(&local_base) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "unsafe local data path",
                )
                .into());
            }
            root.push(if cfg!(debug_assertions) {
                "development"
            } else {
                "production"
            });
            tauri::async_runtime::spawn(initialize_local_storage(root, local));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_runtime_status,
            get_local_storage_status
        ])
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
