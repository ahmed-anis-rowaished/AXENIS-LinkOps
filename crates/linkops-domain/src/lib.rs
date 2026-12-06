//! Minimal domain primitives for the executable foundation.
//! This crate intentionally has no desktop, storage, or network dependency.

use std::fmt;

pub const PRODUCT_NAME: &str = "AXENIS LinkOps";
pub const APPLICATION_IDENTIFIER: &str = "com.axenis.linkops";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationMode {
    LocalOnly,
}

impl OperationMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::LocalOnly => "Local only",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildMode {
    Development,
    Production,
}

impl BuildMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Development => "Development",
            Self::Production => "Production",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationIdentity {
    product_name: String,
    identifier: String,
    version: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdentityError {
    EmptyProductName,
    InvalidIdentifier,
    InvalidVersion,
}

impl fmt::Display for IdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyProductName => "application product name is empty",
            Self::InvalidIdentifier => "application identifier is invalid",
            Self::InvalidVersion => "application version must be major.minor.patch",
        };
        f.write_str(message)
    }
}

impl std::error::Error for IdentityError {}

impl ApplicationIdentity {
    pub fn new(
        product_name: impl Into<String>,
        identifier: impl Into<String>,
        version: impl Into<String>,
    ) -> Result<Self, IdentityError> {
        let product_name = product_name.into();
        let identifier = identifier.into();
        let version = version.into();
        if product_name.trim().is_empty() {
            return Err(IdentityError::EmptyProductName);
        }
        let segments: Vec<_> = identifier.split('.').collect();
        if segments.len() < 3
            || segments.iter().any(|segment| {
                segment.is_empty()
                    || segment.starts_with('-')
                    || segment.ends_with('-')
                    || !segment
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
        {
            return Err(IdentityError::InvalidIdentifier);
        }
        let parts: Vec<_> = version.split('.').collect();
        if parts.len() != 3
            || parts
                .iter()
                .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
        {
            return Err(IdentityError::InvalidVersion);
        }
        Ok(Self {
            product_name,
            identifier,
            version,
        })
    }

    pub fn product_name(&self) -> &str {
        &self.product_name
    }

    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    pub fn version(&self) -> &str {
        &self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_accepts_explicit_local_product_metadata() {
        let identity =
            ApplicationIdentity::new(PRODUCT_NAME, APPLICATION_IDENTIFIER, "0.1.0").unwrap();
        assert_eq!(identity.product_name(), PRODUCT_NAME);
        assert_eq!(identity.identifier(), APPLICATION_IDENTIFIER);
        assert_eq!(identity.version(), "0.1.0");
        assert_eq!(OperationMode::LocalOnly.label(), "Local only");
    }

    #[test]
    fn identity_rejects_invalid_metadata() {
        assert_eq!(
            ApplicationIdentity::new("  ", APPLICATION_IDENTIFIER, "0.1.0"),
            Err(IdentityError::EmptyProductName)
        );
        assert_eq!(
            ApplicationIdentity::new(PRODUCT_NAME, "invalid identifier", "0.1.0"),
            Err(IdentityError::InvalidIdentifier)
        );
        assert_eq!(
            ApplicationIdentity::new(PRODUCT_NAME, "com..linkops", "0.1.0"),
            Err(IdentityError::InvalidIdentifier)
        );
        assert_eq!(
            ApplicationIdentity::new(PRODUCT_NAME, APPLICATION_IDENTIFIER, "preview"),
            Err(IdentityError::InvalidVersion)
        );
    }
}
