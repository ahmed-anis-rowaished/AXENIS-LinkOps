import { useEffect, useState } from 'react'
import {
  getLocalStorageStatus,
  getRuntimeStatus,
  toNativeRuntimeError,
} from '../lib/native/runtime'
import type { LocalStorageStatus, RuntimeView } from '../types/runtime'
import '../styles/app.css'

const plannedModules = [
  ['Application design system', 'Planned — PROMPT 04'],
  ['Network discovery', 'Not implemented'],
  ['Device management', 'Not implemented'],
  ['Monitoring service', 'Not implemented'],
  ['AXENIS account integration', 'Deferred'],
] as const

export function App() {
  const [attempt, setAttempt] = useState(0)
  const [view, setView] = useState<RuntimeView>({ kind: 'loading' })
  const [storage, setStorage] = useState<LocalStorageStatus | null>(null)
  const [storageError, setStorageError] = useState(false)

  useEffect(() => {
    let active = true
    let pollTimer: ReturnType<typeof setTimeout> | undefined
    const pollStorage = () => {
      getLocalStorageStatus()
        .then((value) => {
          if (!active) return
          setStorage(value)
          if (value.databaseState === 'initializing')
            pollTimer = setTimeout(pollStorage, 500)
        })
        .catch(() => {
          if (active) setStorageError(true)
        })
    }
    setView({ kind: 'loading' })
    setStorage(null)
    setStorageError(false)
    getRuntimeStatus()
      .then((status) => {
        if (active) {
          setView({ kind: 'ready', status })
          pollStorage()
        }
      })
      .catch((error: unknown) => {
        if (!active) return
        const nativeError = toNativeRuntimeError(error)
        setView(
          nativeError.code === 'NATIVE_UNAVAILABLE'
            ? { kind: 'unavailable' }
            : { kind: 'error', message: nativeError.message },
        )
      })
    return () => {
      active = false
      if (pollTimer) clearTimeout(pollTimer)
    }
  }, [attempt])

  return (
    <main className="shell">
      <div className="ambient ambient-one" aria-hidden="true" />
      <div className="ambient ambient-two" aria-hidden="true" />
      <div className="content">
        <header className="masthead">
          <div className="brand">
            <img src="/axenis-mark.svg" alt="" width="48" height="48" />
            <div>
              <span className="brand-name">AXENIS LinkOps</span>
              <span className="brand-tagline">
                Configure. Connect. Control.
              </span>
            </div>
          </div>
          <span className="edition">LOCAL EDITION · FOUNDATION</span>
        </header>

        <section className="hero" aria-labelledby="hero-title">
          <div className="eyebrow">
            <span className="eyebrow-dot" /> P01 · DESKTOP FOUNDATION
          </div>
          <h1 id="hero-title">Your network workspace starts here.</h1>
          <p className="lead">
            A local desktop foundation for the network operations platform.
            Native core status is shown below; infrastructure capabilities
            arrive in later phases.
          </p>
          <div className="hero-pills">
            <span>Internal version 0.1.0</span>
            <span>Local-only operation</span>
            <span>Unreleased development build</span>
          </div>
        </section>

        <section className="status-grid" aria-label="Foundation status">
          <div className="panel runtime-panel">
            <div className="panel-heading">
              <div>
                <span className="section-kicker">RUNTIME CONNECTION</span>
                <h2>Native core</h2>
              </div>
              <span
                className={
                  view.kind === 'ready' ? 'status-badge ready' : 'status-badge'
                }
              >
                {view.kind === 'ready'
                  ? 'Connected'
                  : view.kind === 'loading'
                    ? 'Checking'
                    : 'Unavailable'}
              </span>
            </div>

            {view.kind === 'loading' && (
              <p role="status" className="status-message">
                Connecting to the local Rust runtime…
              </p>
            )}
            {view.kind === 'ready' && (
              <dl className="runtime-facts">
                <div>
                  <dt>Product</dt>
                  <dd>{view.status.productName}</dd>
                </div>
                <div>
                  <dt>Version</dt>
                  <dd>{view.status.version}</dd>
                </div>
                <div>
                  <dt>Build mode</dt>
                  <dd>{view.status.buildMode}</dd>
                </div>
                <div>
                  <dt>Environment</dt>
                  <dd>
                    {view.status.operatingSystem} · {view.status.architecture}
                  </dd>
                </div>
                <div>
                  <dt>Operation</dt>
                  <dd>{view.status.operationMode}</dd>
                </div>
                <div>
                  <dt>Native core</dt>
                  <dd>
                    {view.status.nativeCoreReady ? 'Ready' : 'Unavailable'}
                  </dd>
                </div>
              </dl>
            )}
            {view.kind === 'unavailable' && (
              <div role="status" className="status-message">
                Browser preview only. Native runtime information is unavailable
                outside the desktop app.
              </div>
            )}
            {view.kind === 'error' && (
              <div role="alert" className="status-message error">
                <p>{view.message}</p>
                <button onClick={() => setAttempt((value) => value + 1)}>
                  Retry connection
                </button>
              </div>
            )}
          </div>

          <div className="panel storage-panel">
            <span className="section-kicker">LOCAL DATA</span>
            <h2>Storage and protection</h2>
            {view.kind === 'unavailable' ? (
              <p>Native local storage is unavailable in browser preview.</p>
            ) : storageError ? (
              <p role="alert">Storage status could not be verified.</p>
            ) : storage === null || storage.databaseState === 'initializing' ? (
              <p>Checking protected local storage…</p>
            ) : storage.databaseState === 'ready' ? (
              <dl className="runtime-facts">
                <div>
                  <dt>SQLite</dt>
                  <dd>Ready · schema {storage.schemaVersion}</dd>
                </div>
                <div>
                  <dt>Workspace</dt>
                  <dd>
                    {storage.workspaceInitialized
                      ? 'Initialized'
                      : 'Unavailable'}
                  </dd>
                </div>
                <div>
                  <dt>Local operator</dt>
                  <dd>
                    {storage.operatorInitialized
                      ? 'Initialized'
                      : 'Unavailable'}
                  </dd>
                </div>
                <div>
                  <dt>Credential vault</dt>
                  <dd>
                    {storage.vaultState === 'ready'
                      ? 'Available'
                      : 'Unavailable'}
                  </dd>
                </div>
              </dl>
            ) : (
              <p role="alert">
                Local storage unavailable ·{' '}
                {storage.errorCode ?? 'STORAGE_UNAVAILABLE'}. Restart or inspect
                local data permissions; no data was reset.
              </p>
            )}
            {storage?.databaseState === 'ready' &&
              storage.vaultState !== 'ready' && (
                <p role="alert">
                  Credential vault unavailable. Protected operations are
                  disabled.
                </p>
              )}
          </div>

          <div className="panel roadmap-panel">
            <span className="section-kicker">IMPLEMENTATION BOUNDARY</span>
            <h2>Planned components</h2>
            <ul>
              {plannedModules.map(([name, state]) => (
                <li key={name}>
                  <span>{name}</span>
                  <strong>{state}</strong>
                </li>
              ))}
            </ul>
          </div>
        </section>
        <footer>
          AXENIS LinkOps · Desktop foundation · No network devices are connected
        </footer>
      </div>
    </main>
  )
}
