//! Native-only current-user DPAPI and restricted vault file operations.
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use thiserror::Error;
use uuid::Uuid;
use zeroize::{Zeroize, Zeroizing};

const MAGIC: &[u8; 4] = b"AXV1";
const MAX_SECRET: usize = 64 * 1024;
const MAX_BLOB: usize = 1024 * 1024;
const MAX_DPAPI_INPUT: usize = 256 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error("protected storage is unavailable")]
    Unavailable,
    #[error("protected data cannot be decrypted in this context")]
    Decrypt,
    #[error("protected record is missing")]
    Missing,
    #[error("protected record is corrupt")]
    Corrupt,
    #[error("protected storage permissions are unsafe")]
    Permissions,
    #[error("protected record input is invalid")]
    InvalidInput,
    #[error("protected storage I/O failed")]
    Io(#[from] std::io::Error),
}

pub struct Secret(Zeroizing<Vec<u8>>);
impl Secret {
    pub fn new(bytes: Vec<u8>) -> Result<Self, SecurityError> {
        let bytes = Zeroizing::new(bytes);
        if bytes.is_empty() || bytes.len() > MAX_SECRET {
            return Err(SecurityError::InvalidInput);
        }
        Ok(Self(bytes))
    }
    pub fn expose_for_native_operation(&self) -> &[u8] {
        &self.0
    }
}

#[derive(Clone)]
pub struct VaultContext {
    pub installation: Uuid,
    pub workspace: Uuid,
    pub device: Uuid,
    pub purpose: CredentialPurpose,
    pub reference: Uuid,
}
#[derive(Clone, Copy)]
pub enum CredentialPurpose {
    Ssh,
    Snmp,
    Api,
}
impl VaultContext {
    fn entropy(&self) -> Vec<u8> {
        format!(
            "AXENIS LinkOps vault v1|{}|{}|{}|{}|{}",
            self.installation,
            self.workspace,
            self.device,
            match self.purpose {
                CredentialPurpose::Ssh => "ssh",
                CredentialPurpose::Snmp => "snmp",
                CredentialPurpose::Api => "api",
            },
            self.reference
        )
        .into_bytes()
    }
}

pub trait CredentialVault {
    fn store(&self, context: &VaultContext, secret: &Secret) -> Result<(), SecurityError>;
    fn retrieve(&self, context: &VaultContext) -> Result<Secret, SecurityError>;
    fn replace(&self, context: &VaultContext, secret: &Secret) -> Result<(), SecurityError>;
    fn remove(&self, context: &VaultContext) -> Result<(), SecurityError>;
    fn exists(&self, context: &VaultContext) -> bool;
    fn available(&self) -> bool;
}

pub struct FileVault {
    dir: PathBuf,
}
impl FileVault {
    pub fn open(dir: &Path) -> Result<Self, SecurityError> {
        protect_directory(dir)?;
        let challenge = Secret::new(vec![1, 2, 3])?;
        let test = dpapi_protect(&challenge.0, b"AXENIS LinkOps availability")?;
        let roundtrip = dpapi_unprotect(&test, b"AXENIS LinkOps availability")?;
        if roundtrip.as_slice() != challenge.expose_for_native_operation() {
            return Err(SecurityError::Unavailable);
        }
        Ok(Self {
            dir: dir.to_path_buf(),
        })
    }
    fn path(&self, context: &VaultContext) -> PathBuf {
        self.dir.join(format!("{}.axv", context.reference))
    }
    fn write(
        &self,
        context: &VaultContext,
        secret: &Secret,
        overwrite: bool,
    ) -> Result<(), SecurityError> {
        let path = self.path(context);
        if !overwrite && path.exists() {
            return Err(SecurityError::InvalidInput);
        }
        let blob = dpapi_protect(secret.expose_for_native_operation(), &context.entropy())?;
        if blob.len() > MAX_BLOB {
            return Err(SecurityError::InvalidInput);
        }
        let temp = self.dir.join(format!("{}.pending", Uuid::new_v4()));
        let result = (|| -> Result<(), SecurityError> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            protect_file(&temp)?;
            file.write_all(MAGIC)?;
            file.write_all(&(blob.len() as u32).to_le_bytes())?;
            file.write_all(&blob)?;
            file.sync_all()?;
            drop(file);
            let retired = if overwrite && path.exists() {
                let retired = self.dir.join(format!("{}.retired", Uuid::new_v4()));
                fs::rename(&path, &retired)?;
                Some(retired)
            } else {
                None
            };
            if let Err(error) = fs::rename(&temp, &path) {
                if let Some(retired) = retired {
                    fs::rename(retired, &path)?;
                }
                return Err(SecurityError::Io(error));
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}
impl CredentialVault for FileVault {
    fn store(&self, context: &VaultContext, secret: &Secret) -> Result<(), SecurityError> {
        self.write(context, secret, false)
    }
    fn retrieve(&self, context: &VaultContext) -> Result<Secret, SecurityError> {
        let path = self.path(context);
        verify_file(&path)?;
        let file = fs::File::open(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                SecurityError::Missing
            } else {
                SecurityError::Io(e)
            }
        })?;
        let mut bytes = Vec::new();
        file.take((MAX_BLOB + 9) as u64).read_to_end(&mut bytes)?;
        if bytes.len() < 8 || &bytes[..4] != MAGIC || bytes.len() > MAX_BLOB + 8 {
            return Err(SecurityError::Corrupt);
        }
        let length = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        if length != bytes.len() - 8 {
            return Err(SecurityError::Corrupt);
        }
        let plaintext = dpapi_unprotect(&bytes[8..], &context.entropy())?;
        Secret::new(plaintext.to_vec())
    }
    fn replace(&self, context: &VaultContext, secret: &Secret) -> Result<(), SecurityError> {
        self.retrieve(context)?;
        self.write(context, secret, true)
    }
    fn remove(&self, context: &VaultContext) -> Result<(), SecurityError> {
        self.retrieve(context)?;
        fs::remove_file(self.path(context))?;
        Ok(())
    }
    fn exists(&self, context: &VaultContext) -> bool {
        self.retrieve(context).is_ok()
    }
    fn available(&self) -> bool {
        verify_file(&self.dir).is_ok()
            && dpapi_protect(b"availability", b"AXENIS LinkOps availability")
                .and_then(|blob| dpapi_unprotect(&blob, b"AXENIS LinkOps availability"))
                .is_ok()
    }
}

#[cfg(windows)]
fn dpapi_protect(input: &[u8], entropy: &[u8]) -> Result<Vec<u8>, SecurityError> {
    dpapi(input, entropy, true)
}
#[cfg(windows)]
fn dpapi_unprotect(input: &[u8], entropy: &[u8]) -> Result<Zeroizing<Vec<u8>>, SecurityError> {
    Ok(Zeroizing::new(dpapi(input, entropy, false)?))
}
#[cfg(windows)]
fn dpapi(input: &[u8], entropy: &[u8], protect: bool) -> Result<Vec<u8>, SecurityError> {
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    };
    if input.len() > MAX_DPAPI_INPUT || entropy.len() > 1024 {
        return Err(SecurityError::InvalidInput);
    }
    let source = CRYPT_INTEGER_BLOB {
        cbData: input.len() as u32,
        pbData: input.as_ptr() as *mut u8,
    };
    let binding = CRYPT_INTEGER_BLOB {
        cbData: entropy.len() as u32,
        pbData: entropy.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    let ok = unsafe {
        if protect {
            CryptProtectData(
                &source,
                std::ptr::null(),
                &binding,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &source,
                std::ptr::null_mut(),
                &binding,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    if ok == 0 {
        return Err(if protect {
            SecurityError::Unavailable
        } else {
            SecurityError::Decrypt
        });
    }
    let result =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    if !protect {
        unsafe {
            std::ptr::write_bytes(output.pbData, 0, output.cbData as usize);
        }
    }
    unsafe {
        LocalFree(output.pbData as *mut std::ffi::c_void);
    }
    Ok(result)
}
#[cfg(not(windows))]
fn dpapi_protect(_: &[u8], _: &[u8]) -> Result<Vec<u8>, SecurityError> {
    Err(SecurityError::Unavailable)
}
#[cfg(not(windows))]
fn dpapi_unprotect(_: &[u8], _: &[u8]) -> Result<Zeroizing<Vec<u8>>, SecurityError> {
    Err(SecurityError::Unavailable)
}

pub fn protect_backup(input: &[u8]) -> Result<Vec<u8>, SecurityError> {
    let mut protected = MAGIC.to_vec();
    protected.extend(dpapi_protect(input, b"AXENIS LinkOps database backup v1")?);
    Ok(protected)
}
pub fn unprotect_backup(input: &[u8]) -> Result<Zeroizing<Vec<u8>>, SecurityError> {
    if !input.starts_with(MAGIC) {
        return Err(SecurityError::Corrupt);
    }
    dpapi_unprotect(&input[4..], b"AXENIS LinkOps database backup v1")
}

#[cfg(windows)]
pub fn operator_identity_reference(dir: &Path) -> Result<Uuid, SecurityError> {
    protect_directory(dir)?;
    let path = dir.join("operator.identity");
    let sid = Zeroizing::new(current_user_sid()?);
    if path.exists() {
        verify_file(&path)?;
        let data = fs::read(&path)?;
        if !data.starts_with(MAGIC) || data.len() > 4096 {
            return Err(SecurityError::Corrupt);
        }
        let plain = dpapi_unprotect(&data[4..], b"AXENIS LinkOps local operator v1")?;
        let raw = std::str::from_utf8(&plain).map_err(|_| SecurityError::Corrupt)?;
        let (id, stored_sid) = raw.split_once('|').ok_or(SecurityError::Corrupt)?;
        if stored_sid != sid.as_str() {
            return Err(SecurityError::Permissions);
        }
        return Uuid::parse_str(id).map_err(|_| SecurityError::Corrupt);
    }
    let id = Uuid::new_v4();
    let mut raw = Zeroizing::new(format!("{}|{}", id, sid.as_str()));
    let mut blob = MAGIC.to_vec();
    blob.extend(dpapi_protect(
        raw.as_bytes(),
        b"AXENIS LinkOps local operator v1",
    )?);
    raw.zeroize();
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    protect_file(&path)?;
    file.write_all(&blob)?;
    file.sync_all()?;
    Ok(id)
}

#[cfg(windows)]
mod acl;
#[cfg(windows)]
pub use acl::{current_user_sid, protect_directory, protect_file, verify_file};
#[cfg(not(windows))]
pub fn protect_directory(_: &Path) -> Result<(), SecurityError> {
    Err(SecurityError::Unavailable)
}
#[cfg(not(windows))]
pub fn protect_file(_: &Path) -> Result<(), SecurityError> {
    Err(SecurityError::Unavailable)
}
#[cfg(not(windows))]
pub fn verify_file(_: &Path) -> Result<(), SecurityError> {
    Err(SecurityError::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn dpapi_roundtrip_and_wrong_context() {
        let source = Secret::new(b"synthetic-test-only".to_vec()).unwrap();
        let protected = dpapi_protect(source.expose_for_native_operation(), b"context-a").unwrap();
        assert_eq!(
            dpapi_unprotect(&protected, b"context-a")
                .unwrap()
                .as_slice(),
            source.expose_for_native_operation()
        );
        assert!(dpapi_unprotect(&protected, b"context-b").is_err());
    }
    #[cfg(windows)]
    #[test]
    fn vault_rejects_wrong_device_and_tampering() {
        let dir = tempfile::tempdir().unwrap();
        let vault = FileVault::open(&dir.path().join("vault")).unwrap();
        let mut context = VaultContext {
            installation: Uuid::new_v4(),
            workspace: Uuid::new_v4(),
            device: Uuid::new_v4(),
            purpose: CredentialPurpose::Ssh,
            reference: Uuid::new_v4(),
        };
        let secret = Secret::new(b"synthetic-test-only".to_vec()).unwrap();
        vault.store(&context, &secret).unwrap();
        assert_eq!(
            vault
                .retrieve(&context)
                .unwrap()
                .expose_for_native_operation(),
            secret.expose_for_native_operation()
        );
        let original_device = context.device;
        context.device = Uuid::new_v4();
        assert!(vault.retrieve(&context).is_err());
        context.device = original_device;
        let replacement = Secret::new(b"replacement-test-only".to_vec()).unwrap();
        vault.replace(&context, &replacement).unwrap();
        assert_eq!(
            vault
                .retrieve(&context)
                .unwrap()
                .expose_for_native_operation(),
            replacement.expose_for_native_operation()
        );
        let path = vault.path(&context);
        let mut bytes = fs::read(&path).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&path, bytes).unwrap();
        assert!(vault.retrieve(&context).is_err());
        let next = VaultContext {
            reference: Uuid::new_v4(),
            ..context
        };
        vault.store(&next, &replacement).unwrap();
        vault.remove(&next).unwrap();
        assert!(!vault.exists(&next));
    }
}
