# P01-03 local database recovery

The initial snapshot implementation is bounded to 256 MiB. Larger databases require a future streaming protection path; backup reports an error rather than silently writing an unprotected file.

`Storage::backup_to` uses SQLite `VACUUM INTO` to obtain a consistent snapshot while WAL is active. The temporary SQLite file is created only inside a restricted backup directory, read into native memory, DPAPI protected, and written to a versioned `AXDB1` file with schema version. The temporary file is deleted after publication or failure; SSD physical erasure is not claimed. The final file is owner-only and protected before it is populated. DPAPI supplies authenticated integrity of the protected payload. Backup metadata is minimal and contains no secret values.

`Storage::restore_to_empty_dir` accepts only a new destination, verifies the backup ACL, format, schema version and DPAPI decryption, writes into a restricted directory, then opens SQLite and checks integrity/migration state. It cannot replace an active database and has no Tauri command. Tests use disposable directories. If recovery fails, the destination is retained for inspection rather than silently resetting the source.

This is a database-only snapshot. Credential blobs are excluded, and restored credential references require re-entry or an explicitly reviewed vault recovery procedure. It is not a complete portable backup. A different Windows user, profile or machine may not decrypt the DPAPI backup. User-facing backup management, portable workspace export and production restore are deferred to P08 task 32.

For an operator facing an initialization failure today: close the application, preserve the entire application-data directory including WAL/SHM and vault, avoid modifying the original database, and diagnose the safe error code. Recovery tooling must work on an isolated copy. Do not copy only the active SQLite main file or delete a failed store to make startup succeed.
