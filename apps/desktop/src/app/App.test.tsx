import { fireEvent, render, screen } from '@testing-library/react'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { App } from './App'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  isTauri: vi.fn(),
}))

const status = {
  productName: 'AXENIS LinkOps',
  identifier: 'com.axenis.linkops',
  version: '0.1.0',
  buildMode: 'Development',
  operatingSystem: 'windows',
  architecture: 'x86_64',
  operationMode: 'Local only',
  nativeCoreReady: true,
}

beforeEach(() => {
  vi.resetAllMocks()
  vi.mocked(isTauri).mockReturnValue(true)
})

describe('desktop foundation', () => {
  it('shows loading while the native command is pending', () => {
    vi.mocked(invoke).mockReturnValue(new Promise(() => {}))
    render(<App />)
    expect(screen.getByRole('status')).toHaveTextContent(
      'Connecting to the local Rust runtime',
    )
  })

  it('renders actual native command data and honest planned states', async () => {
    vi.mocked(invoke).mockResolvedValue(status)
    render(<App />)
    expect(await screen.findByText('windows · x86_64')).toBeInTheDocument()
    expect(screen.getByText('Not implemented — PROMPT 03')).toBeInTheDocument()
    expect(screen.getByText('Deferred')).toBeInTheDocument()
    expect(invoke).toHaveBeenCalledWith('get_runtime_status')
  })

  it('shows a safe command failure and retries successfully', async () => {
    vi.mocked(invoke)
      .mockRejectedValueOnce({
        code: 'CORE_NOT_READY',
        message: 'The native core is not ready.',
      })
      .mockResolvedValueOnce(status)
    render(<App />)
    expect(await screen.findByRole('alert')).toHaveTextContent(
      'The native core is not ready.',
    )
    fireEvent.click(screen.getByRole('button', { name: 'Retry connection' }))
    expect(await screen.findByText('windows · x86_64')).toBeInTheDocument()
    expect(invoke).toHaveBeenCalledTimes(2)
  })

  it('labels a browser preview without fabricating a native response', async () => {
    vi.mocked(isTauri).mockReturnValue(false)
    render(<App />)
    expect(await screen.findByText(/Browser preview only/)).toBeInTheDocument()
    expect(invoke).not.toHaveBeenCalled()
  })

  it('does not expose unknown native error details', async () => {
    vi.mocked(invoke).mockRejectedValue(new Error('secret internal path'))
    render(<App />)
    expect(await screen.findByRole('alert')).toHaveTextContent(
      'The native runtime did not respond.',
    )
    expect(screen.queryByText(/secret internal path/)).not.toBeInTheDocument()
  })
})
