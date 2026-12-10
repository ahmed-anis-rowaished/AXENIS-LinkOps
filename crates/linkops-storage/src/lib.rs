//! File-backed, single-owner SQLite foundation. No device I/O is performed here.
use linkops_security::{
    protect_backup, protect_directory, protect_file, unprotect_backup, verify_file,
    CredentialPurpose, CredentialVault, FileVault, Secret, VaultContext,
};
use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    Row, SqlitePool,
};
use std::{
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
    time::Duration,
};
use thiserror::Error;
use uuid::Uuid;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
pub const SCHEMA_VERSION: i64 = 3;
const MAX_BACKUP_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database is owned by another process")]
    Busy,
    #[error("database schema is newer than this application")]
    IncompatibleSchema,
    #[error("database integrity check failed")]
    Integrity,
    #[error("database migration failed")]
    Migration,
    #[error("database access failed")]
    Database(#[from] sqlx::Error),
    #[error("storage path is unavailable")]
    Path(#[from] std::io::Error),
    #[error("invalid input")]
    InvalidInput,
    #[error("protected database backup failed")]
    Backup,
    #[error("credential vault operation failed")]
    Vault,
}

pub struct Storage {
    pool: SqlitePool,
    _owner: File,
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bootstrap {
    pub installation_id: String,
    pub workspace_id: String,
    pub operator_id: String,
    pub schema_version: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy)]
pub struct CredentialScope<'a> {
    pub installation: &'a str,
    pub workspace: &'a str,
    pub device: &'a str,
    pub operator: &'a str,
    pub purpose: CredentialPurpose,
}
impl Theme {
    fn as_str(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl Storage {
    pub async fn open(data_dir: &Path) -> Result<Self, StorageError> {
        std::fs::create_dir_all(data_dir)?;
        let owner_path = data_dir.join("owner.lock");
        let mut lock = OpenOptions::new();
        lock.read(true).write(true).create(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            lock.share_mode(0);
        }
        let owner = lock.open(owner_path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied
                || matches!(e.raw_os_error(), Some(32 | 33))
            {
                StorageError::Busy
            } else {
                StorageError::Path(e)
            }
        })?;
        let path = data_dir.join("linkops.sqlite3");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Full)
            .busy_timeout(Duration::from_millis(5000));
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await?;
        let result = async {
            let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
                .fetch_one(&pool)
                .await?;
            if integrity != "ok" {
                return Err(StorageError::Integrity);
            }
            let user_version: i64 = sqlx::query_scalar("PRAGMA user_version")
                .fetch_one(&pool)
                .await?;
            if user_version > SCHEMA_VERSION {
                return Err(StorageError::IncompatibleSchema);
            }
            let version: i64 = sqlx::query_scalar(
                "SELECT COALESCE(MAX(version),0) FROM _sqlx_migrations WHERE success = 1",
            )
            .fetch_one(&pool)
            .await
            .unwrap_or(0);
            if version > SCHEMA_VERSION {
                return Err(StorageError::IncompatibleSchema);
            }
            if version > 0 && version < SCHEMA_VERSION {
                let backup_dir = data_dir
                    .parent()
                    .ok_or(StorageError::Backup)?
                    .join("backups");
                create_protected_snapshot(&pool, &backup_dir, version).await?;
            }
            MIGRATOR
                .run(&pool)
                .await
                .map_err(|_| StorageError::Migration)?;
            let fk: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
                .fetch_one(&pool)
                .await?;
            let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
                .fetch_one(&pool)
                .await?;
            let timeout: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
                .fetch_one(&pool)
                .await?;
            let synchronous: i64 = sqlx::query_scalar("PRAGMA synchronous")
                .fetch_one(&pool)
                .await?;
            if fk != 1 || journal.to_lowercase() != "wal" || timeout != 5000 || synchronous != 2 {
                return Err(StorageError::Integrity);
            }
            Ok(())
        }
        .await;
        if let Err(error) = result {
            pool.close().await;
            return Err(error);
        }
        Ok(Self {
            pool,
            _owner: owner,
            path,
        })
    }

    pub fn database_path(&self) -> &Path {
        &self.path
    }
    pub async fn close(self) {
        self.pool.close().await;
    }

    pub async fn bootstrap(&self, identity_ref: &str) -> Result<Bootstrap, StorageError> {
        if Uuid::parse_str(identity_ref).is_err() {
            return Err(StorageError::InvalidInput);
        }
        let mut tx = self.pool.begin().await?;
        let installation_id =
            match sqlx::query_scalar::<_, String>("SELECT id FROM installations WHERE singleton=1")
                .fetch_optional(&mut *tx)
                .await?
            {
                Some(id) => id,
                None => {
                    let id = Uuid::new_v4().to_string();
                    sqlx::query("INSERT INTO installations(singleton,id) VALUES(1,?)")
                        .bind(&id)
                        .execute(&mut *tx)
                        .await?;
                    id
                }
            };
        let workspace_id = match sqlx::query_scalar::<_, String>(
            "SELECT id FROM workspaces ORDER BY created_at,id LIMIT 1",
        )
        .fetch_optional(&mut *tx)
        .await?
        {
            Some(id) => id,
            None => {
                let id = Uuid::new_v4().to_string();
                sqlx::query("INSERT INTO workspaces(id,name) VALUES(?, 'Local workspace')")
                    .bind(&id)
                    .execute(&mut *tx)
                    .await?;
                id
            }
        };
        let operator_id = match sqlx::query_scalar::<_, String>(
            "SELECT id FROM local_operators WHERE workspace_id=? AND identity_ref=?",
        )
        .bind(&workspace_id)
        .bind(identity_ref)
        .fetch_optional(&mut *tx)
        .await?
        {
            Some(id) => id,
            None => {
                let id = Uuid::new_v4().to_string();
                sqlx::query(
                    "INSERT INTO local_operators(id,workspace_id,identity_ref) VALUES(?,?,?)",
                )
                .bind(&id)
                .bind(&workspace_id)
                .bind(identity_ref)
                .execute(&mut *tx)
                .await?;
                id
            }
        };
        sqlx::query("INSERT OR IGNORE INTO application_settings(workspace_id,key,value) VALUES(?,'theme','system')")
            .bind(&workspace_id).execute(&mut *tx).await?;
        sqlx::query("INSERT OR IGNORE INTO application_settings(workspace_id,key,value) VALUES(?,'locale','en')")
            .bind(&workspace_id).execute(&mut *tx).await?;
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_logs WHERE action='application_initialized'",
        )
        .fetch_one(&mut *tx)
        .await?;
        if count == 0 {
            sqlx::query("INSERT INTO audit_logs(id,workspace_id,operator_id,action,outcome,target_type,target_id,correlation_id) VALUES(?,?,?,'application_initialized','succeeded','installation',?,?)")
                .bind(Uuid::new_v4().to_string()).bind(&workspace_id).bind(&operator_id)
                .bind(&installation_id).bind(Uuid::new_v4().to_string()).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(Bootstrap {
            installation_id,
            workspace_id,
            operator_id,
            schema_version: SCHEMA_VERSION,
        })
    }

    pub async fn set_theme(
        &self,
        workspace_id: &str,
        operator_id: &str,
        theme: Theme,
    ) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        let changed = sqlx::query(
            "UPDATE application_settings SET value=? WHERE workspace_id=? AND key='theme'",
        )
        .bind(theme.as_str())
        .bind(workspace_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if changed != 1 {
            return Err(StorageError::InvalidInput);
        }
        sqlx::query("INSERT INTO audit_logs(id,workspace_id,operator_id,action,outcome,target_type,target_id,correlation_id) VALUES(?,?,?,'settings_updated','succeeded','workspace',?,?)")
            .bind(Uuid::new_v4().to_string()).bind(workspace_id).bind(operator_id)
            .bind(workspace_id).bind(Uuid::new_v4().to_string()).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn theme(&self, workspace_id: &str) -> Result<Theme, StorageError> {
        let value: String = sqlx::query_scalar(
            "SELECT value FROM application_settings WHERE workspace_id=? AND key='theme'",
        )
        .bind(workspace_id)
        .fetch_one(&self.pool)
        .await?;
        match value.as_str() {
            "system" => Ok(Theme::System),
            "light" => Ok(Theme::Light),
            "dark" => Ok(Theme::Dark),
            _ => Err(StorageError::Integrity),
        }
    }

    pub async fn create_site(
        &self,
        workspace_id: &str,
        name: &str,
    ) -> Result<String, StorageError> {
        if name.trim().is_empty() || name.len() > 128 {
            return Err(StorageError::InvalidInput);
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO sites(id,workspace_id,name) VALUES(?,?,?)")
            .bind(&id)
            .bind(workspace_id)
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(id)
    }

    pub async fn create_device(
        &self,
        workspace_id: &str,
        site_id: Option<&str>,
        name: &str,
    ) -> Result<String, StorageError> {
        if name.trim().is_empty() || name.len() > 128 {
            return Err(StorageError::InvalidInput);
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO devices(id,workspace_id,site_id,display_name) VALUES(?,?,?,?)")
            .bind(&id)
            .bind(workspace_id)
            .bind(site_id)
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(id)
    }

    pub async fn create_network_profile(
        &self,
        workspace_id: &str,
        name: &str,
        scope_cidr: Option<&str>,
    ) -> Result<String, StorageError> {
        if name.trim().is_empty() || name.len() > 128 || scope_cidr.is_some_and(|s| !valid_cidr(s))
        {
            return Err(StorageError::InvalidInput);
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO network_profiles(id,workspace_id,name,scope_cidr) VALUES(?,?,?,?)",
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(name)
        .bind(scope_cidr)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn create_interface(
        &self,
        workspace_id: &str,
        device_id: &str,
        stable_name: &str,
    ) -> Result<String, StorageError> {
        if stable_name.trim().is_empty() || stable_name.len() > 128 {
            return Err(StorageError::InvalidInput);
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO device_interfaces(id,workspace_id,device_id,stable_name) VALUES(?,?,?,?)",
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(device_id)
        .bind(stable_name)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn add_address(
        &self,
        workspace_id: &str,
        device_id: &str,
        interface_id: Option<&str>,
        scope_id: &str,
        address: std::net::IpAddr,
    ) -> Result<String, StorageError> {
        let id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO device_addresses(id,workspace_id,device_id,interface_id,scope_id,address) VALUES(?,?,?,?,?,?)")
            .bind(&id).bind(workspace_id).bind(device_id).bind(interface_id).bind(scope_id).bind(address.to_string())
            .execute(&self.pool).await?;
        Ok(id)
    }

    pub async fn store_credential(
        &self,
        vault: &FileVault,
        scope: &CredentialScope<'_>,
        secret: &Secret,
    ) -> Result<String, StorageError> {
        let CredentialScope {
            installation,
            workspace,
            device,
            operator,
            purpose,
        } = *scope;
        let installed: String =
            sqlx::query_scalar("SELECT id FROM installations WHERE singleton=1")
                .fetch_one(&self.pool)
                .await?;
        if installed != installation {
            return Err(StorageError::InvalidInput);
        }
        let purpose_name = match purpose {
            CredentialPurpose::Ssh => "ssh",
            CredentialPurpose::Snmp => "snmp",
            CredentialPurpose::Api => "api",
        };
        let reference = Uuid::new_v4();
        let context = VaultContext {
            installation: parse_id(installation)?,
            workspace: parse_id(workspace)?,
            device: parse_id(device)?,
            purpose,
            reference,
        };
        let id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO credential_references(id,workspace_id,device_id,purpose,vault_id,state) VALUES(?,?,?,?,?,'pending')")
            .bind(&id).bind(workspace).bind(device).bind(purpose_name).bind(reference.to_string()).execute(&self.pool).await?;
        vault
            .store(&context, secret)
            .map_err(|_| StorageError::Vault)?;
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "UPDATE credential_references SET state='ready' WHERE id=? AND state='pending'",
        )
        .bind(&id)
        .execute(&mut *tx)
        .await?;
        append_credential_audit(&mut tx, workspace, operator, "credential_created", &id).await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn credential_available(
        &self,
        vault: &FileVault,
        installation: &str,
        workspace: &str,
        device: &str,
        purpose: CredentialPurpose,
    ) -> Result<bool, StorageError> {
        let purpose_name = match purpose {
            CredentialPurpose::Ssh => "ssh",
            CredentialPurpose::Snmp => "snmp",
            CredentialPurpose::Api => "api",
        };
        let row = sqlx::query("SELECT vault_id,state FROM credential_references WHERE workspace_id=? AND device_id=? AND purpose=?")
            .bind(workspace).bind(device).bind(purpose_name).fetch_optional(&self.pool).await?;
        let Some(row) = row else {
            return Ok(false);
        };
        if row.get::<String, _>("state") != "ready" {
            return Ok(false);
        }
        let context = VaultContext {
            installation: parse_id(installation)?,
            workspace: parse_id(workspace)?,
            device: parse_id(device)?,
            purpose,
            reference: parse_id(row.get("vault_id"))?,
        };
        Ok(vault.exists(&context))
    }

    pub async fn revoke_credential(
        &self,
        vault: &FileVault,
        installation: &str,
        workspace: &str,
        device: &str,
        operator: &str,
        purpose: CredentialPurpose,
    ) -> Result<(), StorageError> {
        let purpose_name = match purpose {
            CredentialPurpose::Ssh => "ssh",
            CredentialPurpose::Snmp => "snmp",
            CredentialPurpose::Api => "api",
        };
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query("SELECT id,vault_id,state FROM credential_references WHERE workspace_id=? AND device_id=? AND purpose=?")
            .bind(workspace).bind(device).bind(purpose_name).fetch_one(&mut *tx).await?;
        let id: String = row.get("id");
        sqlx::query("UPDATE credential_references SET state='revoked' WHERE id=?")
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        append_credential_audit(&mut tx, workspace, operator, "credential_revoked", &id).await?;
        tx.commit().await?;
        let context = VaultContext {
            installation: parse_id(installation)?,
            workspace: parse_id(workspace)?,
            device: parse_id(device)?,
            purpose,
            reference: parse_id(row.get("vault_id"))?,
        };
        vault.remove(&context).map_err(|_| StorageError::Vault)
    }

    pub async fn rotate_credential(
        &self,
        vault: &FileVault,
        scope: &CredentialScope<'_>,
        secret: &Secret,
    ) -> Result<(), StorageError> {
        let CredentialScope {
            installation,
            workspace,
            device,
            operator,
            purpose,
        } = *scope;
        let purpose_name = match purpose {
            CredentialPurpose::Ssh => "ssh",
            CredentialPurpose::Snmp => "snmp",
            CredentialPurpose::Api => "api",
        };
        let row = sqlx::query("SELECT id,vault_id FROM credential_references WHERE workspace_id=? AND device_id=? AND purpose=? AND state='ready'")
            .bind(workspace).bind(device).bind(purpose_name).fetch_one(&self.pool).await?;
        let old = VaultContext {
            installation: parse_id(installation)?,
            workspace: parse_id(workspace)?,
            device: parse_id(device)?,
            purpose,
            reference: parse_id(row.get("vault_id"))?,
        };
        if !vault.exists(&old) {
            return Err(StorageError::Vault);
        }
        let next = VaultContext {
            reference: Uuid::new_v4(),
            ..old
        };
        vault
            .store(&next, secret)
            .map_err(|_| StorageError::Vault)?;
        let id: String = row.get("id");
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE credential_references SET vault_id=?,rotated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=? AND state='ready'")
            .bind(next.reference.to_string()).bind(&id).execute(&mut *tx).await?;
        append_credential_audit(&mut tx, workspace, operator, "credential_rotated", &id).await?;
        tx.commit().await?;
        // The superseded encrypted blob is deliberately retained for explicit reconciliation.
        Ok(())
    }

    pub async fn reconcile_credentials(
        &self,
        vault: &FileVault,
        installation: &str,
        workspace: &str,
        operator: &str,
    ) -> Result<u64, StorageError> {
        let rows = sqlx::query("SELECT id,device_id,purpose,vault_id FROM credential_references WHERE workspace_id=? AND state='ready'")
            .bind(workspace).fetch_all(&self.pool).await?;
        let mut unavailable = 0;
        for row in rows {
            let purpose = match row.get::<&str, _>("purpose") {
                "ssh" => CredentialPurpose::Ssh,
                "snmp" => CredentialPurpose::Snmp,
                "api" => CredentialPurpose::Api,
                _ => return Err(StorageError::Integrity),
            };
            let context = VaultContext {
                installation: parse_id(installation)?,
                workspace: parse_id(workspace)?,
                device: parse_id(row.get("device_id"))?,
                purpose,
                reference: parse_id(row.get("vault_id"))?,
            };
            if !vault.exists(&context) {
                let id: String = row.get("id");
                let mut tx = self.pool.begin().await?;
                sqlx::query("UPDATE credential_references SET state='unavailable' WHERE id=? AND state='ready'")
                    .bind(&id).execute(&mut *tx).await?;
                append_credential_audit(
                    &mut tx,
                    workspace,
                    operator,
                    "credential_unavailable",
                    &id,
                )
                .await?;
                tx.commit().await?;
                unavailable += 1;
            }
        }
        Ok(unavailable)
    }

    pub async fn schema_version(&self) -> Result<i64, StorageError> {
        let row = sqlx::query("SELECT MAX(version) AS v FROM _sqlx_migrations WHERE success=1")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.get::<i64, _>("v"))
    }

    pub async fn backup_to(&self, backup_dir: &Path) -> Result<PathBuf, StorageError> {
        create_protected_snapshot(&self.pool, backup_dir, self.schema_version().await?).await
    }

    /// Only creates a new isolated database file; never replaces an active database.
    pub async fn restore_to_empty_dir(backup: &Path, target: &Path) -> Result<Self, StorageError> {
        if target.exists() {
            return Err(StorageError::InvalidInput);
        }
        verify_file(backup).map_err(|_| StorageError::Backup)?;
        let data = std::fs::read(backup)?;
        if data.len() as u64 > MAX_BACKUP_BYTES + 4096 {
            return Err(StorageError::Backup);
        }
        if data.len() < 17 || &data[..5] != b"AXDB1" {
            return Err(StorageError::Backup);
        }
        let version = i64::from_le_bytes(data[5..13].try_into().unwrap());
        if !(1..=SCHEMA_VERSION).contains(&version) {
            return Err(StorageError::IncompatibleSchema);
        }
        let plaintext = unprotect_backup(&data[13..]).map_err(|_| StorageError::Backup)?;
        protect_directory(target).map_err(|_| StorageError::Backup)?;
        let path = target.join("linkops.sqlite3");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        protect_file(&path).map_err(|_| StorageError::Backup)?;
        use std::io::Write;
        file.write_all(&plaintext)?;
        file.sync_all()?;
        drop(file);
        let restored = Self::open(target).await?;
        if restored.schema_version().await? != version {
            return Err(StorageError::Integrity);
        }
        Ok(restored)
    }
}

fn parse_id(value: &str) -> Result<Uuid, StorageError> {
    Uuid::parse_str(value).map_err(|_| StorageError::InvalidInput)
}

fn valid_cidr(value: &str) -> bool {
    let Some((address, prefix)) = value.split_once('/') else {
        return false;
    };
    let Ok(address) = address.parse::<std::net::IpAddr>() else {
        return false;
    };
    let Ok(prefix) = prefix.parse::<u8>() else {
        return false;
    };
    prefix <= if address.is_ipv4() { 32 } else { 128 } && value.len() <= 64
}

async fn append_credential_audit(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    workspace: &str,
    operator: &str,
    action: &str,
    target: &str,
) -> Result<(), StorageError> {
    sqlx::query("INSERT INTO audit_logs(id,workspace_id,operator_id,action,outcome,target_type,target_id,correlation_id) VALUES(?,?,?,?,'succeeded','credential',?,?)")
        .bind(Uuid::new_v4().to_string()).bind(workspace).bind(operator).bind(action).bind(target)
        .bind(Uuid::new_v4().to_string()).execute(&mut **tx).await?;
    Ok(())
}

async fn create_protected_snapshot(
    pool: &SqlitePool,
    backup_dir: &Path,
    version: i64,
) -> Result<PathBuf, StorageError> {
    protect_directory(backup_dir).map_err(|_| StorageError::Backup)?;
    let id = Uuid::new_v4();
    let snapshot = backup_dir.join(format!("{}.snapshot", id));
    let published = backup_dir.join(format!("{}.axdb", id));
    let result = async {
        let path = snapshot.to_str().ok_or(StorageError::Backup)?;
        sqlx::query("VACUUM INTO ?")
            .bind(path)
            .execute(pool)
            .await?;
        protect_file(&snapshot).map_err(|_| StorageError::Backup)?;
        if std::fs::metadata(&snapshot)?.len() > MAX_BACKUP_BYTES {
            return Err(StorageError::Backup);
        }
        let bytes = std::fs::read(&snapshot)?;
        let protected = protect_backup(&bytes).map_err(|_| StorageError::Backup)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&published)?;
        protect_file(&published).map_err(|_| StorageError::Backup)?;
        use std::io::Write;
        file.write_all(b"AXDB1")?;
        file.write_all(&version.to_le_bytes())?;
        file.write_all(&protected)?;
        file.sync_all()?;
        Ok::<_, StorageError>(published.clone())
    }
    .await;
    let _ = std::fs::remove_file(&snapshot);
    if result.is_err() {
        let _ = std::fs::remove_file(&published);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn initializes_and_persists_without_duplicate_identity() {
        let dir = tempfile::tempdir().unwrap();
        let identity = Uuid::new_v4().to_string();
        let db = Storage::open(dir.path()).await.unwrap();
        let first = db.bootstrap(&identity).await.unwrap();
        assert_eq!(first, db.bootstrap(&identity).await.unwrap());
        assert_eq!(db.schema_version().await.unwrap(), 3);
        db.set_theme(&first.workspace_id, &first.operator_id, Theme::Dark)
            .await
            .unwrap();
        db.close().await;
        let db = Storage::open(dir.path()).await.unwrap();
        assert_eq!(db.bootstrap(&identity).await.unwrap(), first);
        assert_eq!(db.theme(&first.workspace_id).await.unwrap(), Theme::Dark);
    }
    #[tokio::test]
    async fn blocks_cross_workspace_site_reference() {
        let dir = tempfile::tempdir().unwrap();
        let db = Storage::open(dir.path()).await.unwrap();
        let first = db.bootstrap(&Uuid::new_v4().to_string()).await.unwrap();
        let other = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO workspaces(id,name) VALUES(?,'Other')")
            .bind(&other)
            .execute(&db.pool)
            .await
            .unwrap();
        let site = db.create_site(&other, "Synthetic site").await.unwrap();
        assert!(db
            .create_device(&first.workspace_id, Some(&site), "Synthetic device")
            .await
            .is_err());
        let device = db
            .create_device(&first.workspace_id, None, "First device")
            .await
            .unwrap();
        let foreign_device = db
            .create_device(&other, Some(&site), "Second device")
            .await
            .unwrap();
        assert!(db
            .create_interface(&first.workspace_id, &foreign_device, "ether1")
            .await
            .is_err());
        let foreign_profile = db
            .create_network_profile(&other, "Synthetic scope", Some("10.0.0.0/24"))
            .await
            .unwrap();
        assert!(db
            .add_address(
                &first.workspace_id,
                &device,
                None,
                &foreign_profile,
                "10.0.0.1".parse().unwrap()
            )
            .await
            .is_err());
    }
    #[tokio::test]
    async fn ownership_is_exclusive() {
        let dir = tempfile::tempdir().unwrap();
        let db = Storage::open(dir.path()).await.unwrap();
        #[cfg(windows)]
        assert!(matches!(
            Storage::open(dir.path()).await,
            Err(StorageError::Busy)
        ));
        db.close().await;
        assert!(Storage::open(dir.path()).await.is_ok());
    }
    #[tokio::test]
    #[cfg(windows)]
    async fn protected_backup_restores_wal_content_only_to_new_directory() {
        let dir = tempfile::tempdir().unwrap();
        let db = Storage::open(&dir.path().join("data")).await.unwrap();
        let identity = Uuid::new_v4().to_string();
        let initial = db.bootstrap(&identity).await.unwrap();
        db.set_theme(&initial.workspace_id, &initial.operator_id, Theme::Light)
            .await
            .unwrap();
        let backup = db.backup_to(&dir.path().join("backups")).await.unwrap();
        let bytes = std::fs::read(&backup).unwrap();
        assert!(bytes.starts_with(b"AXDB1"));
        assert!(!bytes
            .windows(b"Local workspace".len())
            .any(|part| part == b"Local workspace"));
        let target = dir.path().join("recovery");
        let restored = Storage::restore_to_empty_dir(&backup, &target)
            .await
            .unwrap();
        assert_eq!(
            restored.theme(&initial.workspace_id).await.unwrap(),
            Theme::Light
        );
        assert_eq!(restored.bootstrap(&identity).await.unwrap(), initial);
        assert!(Storage::restore_to_empty_dir(&backup, &target)
            .await
            .is_err());
        let mut tampered = bytes;
        let last = tampered.len() - 1;
        tampered[last] ^= 1;
        std::fs::write(&backup, tampered).unwrap();
        assert!(
            Storage::restore_to_empty_dir(&backup, &dir.path().join("corrupt-recovery"))
                .await
                .is_err()
        );
    }
    #[tokio::test]
    async fn rejects_newer_and_corrupt_database_without_reset() {
        let dir = tempfile::tempdir().unwrap();
        let db = Storage::open(dir.path()).await.unwrap();
        sqlx::query("PRAGMA user_version=999")
            .execute(&db.pool)
            .await
            .unwrap();
        db.close().await;
        assert!(matches!(
            Storage::open(dir.path()).await,
            Err(StorageError::IncompatibleSchema)
        ));
        let other = tempfile::tempdir().unwrap();
        std::fs::write(other.path().join("linkops.sqlite3"), b"not a database").unwrap();
        assert!(Storage::open(other.path()).await.is_err());
        assert_eq!(
            std::fs::read(other.path().join("linkops.sqlite3")).unwrap(),
            b"not a database"
        );
    }
    #[tokio::test]
    #[cfg(windows)]
    async fn credential_pending_failure_never_reports_ready() {
        let dir = tempfile::tempdir().unwrap();
        let db = Storage::open(&dir.path().join("data")).await.unwrap();
        let bootstrap = db.bootstrap(&Uuid::new_v4().to_string()).await.unwrap();
        let device = db
            .create_device(&bootstrap.workspace_id, None, "Synthetic device")
            .await
            .unwrap();
        let vault = FileVault::open(&dir.path().join("vault")).unwrap();
        let secret = Secret::new(b"synthetic-test-only".to_vec()).unwrap();
        let id = db
            .store_credential(
                &vault,
                &CredentialScope {
                    installation: &bootstrap.installation_id,
                    workspace: &bootstrap.workspace_id,
                    device: &device,
                    operator: &bootstrap.operator_id,
                    purpose: CredentialPurpose::Ssh,
                },
                &secret,
            )
            .await
            .unwrap();
        assert!(db
            .credential_available(
                &vault,
                &bootstrap.installation_id,
                &bootstrap.workspace_id,
                &device,
                CredentialPurpose::Ssh
            )
            .await
            .unwrap());
        let vault_id: String =
            sqlx::query_scalar("SELECT vault_id FROM credential_references WHERE id=?")
                .bind(&id)
                .fetch_one(&db.pool)
                .await
                .unwrap();
        std::fs::remove_file(dir.path().join("vault").join(format!("{}.axv", vault_id))).unwrap();
        assert!(!db
            .credential_available(
                &vault,
                &bootstrap.installation_id,
                &bootstrap.workspace_id,
                &device,
                CredentialPurpose::Ssh
            )
            .await
            .unwrap());
    }

    #[tokio::test]
    #[cfg(windows)]
    async fn vault_write_failure_leaves_pending_reference_and_no_ready_credential() {
        let dir = tempfile::tempdir().unwrap();
        let db = Storage::open(&dir.path().join("data")).await.unwrap();
        let bootstrap = db.bootstrap(&Uuid::new_v4().to_string()).await.unwrap();
        let device = db
            .create_device(&bootstrap.workspace_id, None, "Synthetic device")
            .await
            .unwrap();
        let vault_dir = dir.path().join("vault");
        let vault = FileVault::open(&vault_dir).unwrap();
        std::fs::remove_dir(&vault_dir).unwrap();
        let secret = Secret::new(b"synthetic-test-only".to_vec()).unwrap();
        assert!(db
            .store_credential(
                &vault,
                &CredentialScope {
                    installation: &bootstrap.installation_id,
                    workspace: &bootstrap.workspace_id,
                    device: &device,
                    operator: &bootstrap.operator_id,
                    purpose: CredentialPurpose::Ssh
                },
                &secret
            )
            .await
            .is_err());
        let state: String =
            sqlx::query_scalar("SELECT state FROM credential_references WHERE device_id=?")
                .bind(&device)
                .fetch_one(&db.pool)
                .await
                .unwrap();
        assert_eq!(state, "pending");
    }
}
