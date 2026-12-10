export interface RuntimeStatus {
  productName: string
  identifier: string
  version: string
  buildMode: 'Development' | 'Production'
  operatingSystem: string
  architecture: string
  operationMode: 'Local only'
  nativeCoreReady: boolean
}

export interface LocalStorageStatus {
  databaseState:
    | 'initializing'
    | 'ready'
    | 'unavailable'
    | 'busy'
    | 'incompatible_schema'
    | 'integrity_failed'
    | 'migration_failed'
    | 'permission_denied'
  schemaVersion: number | null
  workspaceInitialized: boolean
  operatorInitialized: boolean
  vaultState: 'initializing' | 'ready' | 'unavailable'
  errorCode: string | null
}

export type RuntimeView =
  | { kind: 'loading' }
  | { kind: 'ready'; status: RuntimeStatus }
  | { kind: 'unavailable' }
  | { kind: 'error'; message: string }
