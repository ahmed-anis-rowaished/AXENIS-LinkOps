//! Application use cases independent of the Tauri host.

use linkops_domain::{ApplicationIdentity, BuildMode, OperationMode};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lifecycle {
    Ready,
    Stopped,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeStatus {
    pub product_name: String,
    pub identifier: String,
    pub version: String,
    pub build_mode: &'static str,
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub operation_mode: &'static str,
    pub native_core_ready: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplicationError {
    NotReady,
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotReady => f.write_str("native application core is not ready"),
        }
    }
}

impl std::error::Error for ApplicationError {}

pub struct ApplicationStatusService {
    identity: ApplicationIdentity,
    build_mode: BuildMode,
    lifecycle: Lifecycle,
}

impl ApplicationStatusService {
    pub fn new(identity: ApplicationIdentity, build_mode: BuildMode) -> Self {
        Self {
            identity,
            build_mode,
            lifecycle: Lifecycle::Ready,
        }
    }

    pub fn stop(&mut self) {
        self.lifecycle = Lifecycle::Stopped;
    }

    pub fn runtime_status(&self) -> Result<RuntimeStatus, ApplicationError> {
        if self.lifecycle != Lifecycle::Ready {
            return Err(ApplicationError::NotReady);
        }
        Ok(RuntimeStatus {
            product_name: self.identity.product_name().to_owned(),
            identifier: self.identity.identifier().to_owned(),
            version: self.identity.version().to_owned(),
            build_mode: self.build_mode.label(),
            operating_system: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
            operation_mode: OperationMode::LocalOnly.label(),
            native_core_ready: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linkops_domain::{APPLICATION_IDENTIFIER, PRODUCT_NAME};

    #[test]
    fn status_reports_actual_native_environment_and_only_core_readiness() {
        let identity =
            ApplicationIdentity::new(PRODUCT_NAME, APPLICATION_IDENTIFIER, "0.1.0").unwrap();
        let service = ApplicationStatusService::new(identity, BuildMode::Development);
        let status = service.runtime_status().unwrap();
        assert_eq!(status.product_name, PRODUCT_NAME);
        assert_eq!(status.operating_system, std::env::consts::OS);
        assert_eq!(status.architecture, std::env::consts::ARCH);
        assert_eq!(status.operation_mode, "Local only");
        assert!(status.native_core_ready);
    }

    #[test]
    fn stopped_service_returns_typed_failure() {
        let identity =
            ApplicationIdentity::new(PRODUCT_NAME, APPLICATION_IDENTIFIER, "0.1.0").unwrap();
        let mut service = ApplicationStatusService::new(identity, BuildMode::Production);
        service.stop();
        assert_eq!(service.runtime_status(), Err(ApplicationError::NotReady));
    }
}
