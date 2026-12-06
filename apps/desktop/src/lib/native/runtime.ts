import { invoke, isTauri } from '@tauri-apps/api/core'
import type { RuntimeStatus } from '../../types/runtime'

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
