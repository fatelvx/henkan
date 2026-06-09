import { Component, type ErrorInfo, type ReactNode } from 'react'

interface Props {
  children: ReactNode
}

interface State {
  error: Error | null
}

export class ErrorBoundary extends Component<Props, State> {
  state: State = { error: null }

  static getDerivedStateFromError(error: Error): State {
    return { error }
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('Henkan UI error:', error, info.componentStack)
  }

  render() {
    if (this.state.error) {
      return (
        <div class="h-full flex flex-col items-center justify-center p-8 text-center">
          <div class="w-14 h-14 rounded-2xl bg-red-900/30 flex items-center justify-center mb-4">
            <svg class="w-7 h-7 text-red-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
              <path stroke-linecap="round" stroke-linejoin="round" d="M12 9v3.75m9-.75a9 9 0 11-18 0 9 9 0 0118 0zm-9 3.75h.008v.008H12v-.008z" />
            </svg>
          </div>
          <p class="text-lg font-medium text-surface-200 mb-1">Something went wrong</p>
          <p class="text-sm text-surface-500 max-w-md mb-4">{this.state.error.message}</p>
          <button
            onClick={() => { this.setState({ error: null }); window.location.reload() }}
            class="px-4 py-2 rounded-lg bg-accent text-white text-sm hover:bg-accent-hover transition-colors"
          >
            Reload
          </button>
        </div>
      )
    }

    return this.props.children
  }
}
