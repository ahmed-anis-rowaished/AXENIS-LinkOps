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

export type RuntimeView =
  | { kind: 'loading' }
  | { kind: 'ready'; status: RuntimeStatus }
  | { kind: 'unavailable' }
  | { kind: 'error'; message: string }
