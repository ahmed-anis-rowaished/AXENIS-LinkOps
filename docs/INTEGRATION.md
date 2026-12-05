# Future AXENIS integration contracts

P09 is deferred until local 1.0 completion and approval. No current AXENIS API or repository was inspected. Web Platform, Control Plane, Mobile Applications and NetCard Manager interoperability is **unverified** and needs architecture review before endpoints or schemas are designed.

Proposed ports: IdentityProvider resolves optional account identity; OperatorContext represents local Windows operator without login in 1.0; WorkspaceRepository keeps stable UUIDs and local ownership; CredentialVault owns OS-protected device secrets; IntegrationProvider exchanges explicitly consented data; ExternalAccountMapping links external IDs without replacing local IDs; LocalInstallationIdentity is a local random identifier and never an automatic tracking token.

Linking, authorization and synchronization are separate decisions. Account linking must preserve local workspaces, UUIDs, profiles, templates, telemetry, audit history and OS-protected credentials. No implicit upload, forced migration, credential transfer or monitoring interruption on logout/session expiry/offline state. Unlinking revokes remote tokens and mappings without deleting local data; any queued sync is halted. Migration needs reversible schema/version planning and backup. Threat boundaries are in [security architecture](SECURITY_ARCHITECTURE.md) and [ADR-0010](adr/ADR-0010.md).
