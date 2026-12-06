import { Component, type ReactNode } from 'react'

interface Props {
  children: ReactNode
}

interface State {
  failed: boolean
}

export class ErrorBoundary extends Component<Props, State> {
  state: State = { failed: false }

  static getDerivedStateFromError(): State {
    return { failed: true }
  }

  render(): ReactNode {
    if (this.state.failed) {
      return (
        <main className="fatal-state" role="alert">
          <h1>AXENIS LinkOps could not render</h1>
          <p>
            Restart the application. If the problem continues, report the error.
          </p>
          <button onClick={() => window.location.reload()}>
            Restart interface
          </button>
        </main>
      )
    }
    return this.props.children
  }
}
