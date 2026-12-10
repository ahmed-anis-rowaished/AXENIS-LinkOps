import { invoke, isTauri } from '@tauri-apps/api/core'
import type { LocalStorageStatus, RuntimeStatus } from '../../types/runtime'

export class NativeRuntimeError extends Error {
  constructor(
    public readonly code: string,
    message: string,
  ) {
    super(message)
    this.name = 'NativeRuntimeError'
  }
}

function isRuntimeStatus(value: unknown): value is RuntimeStatus {
  if (typeof value !== 'object' || value === null) return false
  const data = value as Record<string, unknown>
  return (
    typeof data.productName === 'string' &&
    typeof data.identifier === 'string' &&
    typeof data.version === 'string' &&
    (data.buildMode === 'Development' || data.buildMode === 'Production') &&
    typeof data.operatingSystem === 'string' &&
    typeof data.architecture === 'string' &&
    data.operationMode === 'Local only' &&
    data.nativeCoreReady === true
  )
}

export function toNativeRuntimeError(error: unknown): NativeRuntimeError {
  if (error instanceof NativeRuntimeError) return error
  if (typeof error === 'object' && error !== null) {
    const data = error as Record<string, unknown>
    if (typeof data.code === 'string' && typeof data.message === 'string') {
      return new NativeRuntimeError(data.code, data.message)
    }
  }
  return new NativeRuntimeError(
    'NATIVE_COMMAND_FAILED',
    'The native runtime did not respond. Retry or restart the application.',
  )
}

export async function getRuntimeStatus(): Promise<RuntimeStatus> {
  if (!isTauri()) {
    throw new NativeRuntimeError(
      'NATIVE_UNAVAILABLE',
      'This browser preview cannot access the native runtime.',
    )
  }
  try {
    const response: unknown = await invoke('get_runtime_status')
    if (!isRuntimeStatus(response)) {
      throw new NativeRuntimeError(
        'INVALID_NATIVE_RESPONSE',
        'The native runtime returned an invalid status response.',
      )
    }
    return response
  } catch (error) {
    throw toNativeRuntimeError(error)
  }
}

export async function getLocalStorageStatus(): Promise<LocalStorageStatus> {
  if (!isTauri())
    throw new NativeRuntimeError(
      'NATIVE_UNAVAILABLE',
      'This browser preview cannot access local storage.',
    )
  let response: unknown
  try {
    response = await invoke('get_local_storage_status')
  } catch (error) {
    throw toNativeRuntimeError(error)
  }
  if (typeof response !== 'object' || response === null) {
    throw new NativeRuntimeError(
      'INVALID_NATIVE_RESPONSE',
      'The native storage status is invalid.',
    )
  }
  const value = response as Record<string, unknown>
  if (
    ![
      'initializing',
      'ready',
      'unavailable',
      'busy',
      'incompatible_schema',
      'integrity_failed',
      'migration_failed',
      'permission_denied',
    ].includes(String(value.databaseState)) ||
    !['initializing', 'ready', 'unavailable'].includes(
      String(value.vaultState),
    ) ||
    !(
      value.schemaVersion === null ||
      (typeof value.schemaVersion === 'number' &&
        Number.isInteger(value.schemaVersion))
    ) ||
    typeof value.workspaceInitialized !== 'boolean' ||
    typeof value.operatorInitialized !== 'boolean' ||
    !(value.errorCode === null || typeof value.errorCode === 'string')
  ) {
    throw new NativeRuntimeError(
      'INVALID_NATIVE_RESPONSE',
      'The native storage status is invalid.',
    )
  }
  return response as LocalStorageStatus
}
