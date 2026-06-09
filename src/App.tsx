import { useCallback } from 'react'
import { useConverterStore } from './stores/useConverterStore'
import { Header } from './components/Header'
import { DropZone } from './components/DropZone'
import { ConvertPanel } from './components/ConvertPanel'
import type { ConvertDirection } from './types/beatmap'

function App() {
  const {
    sourceFile, beatmap, direction, isConverting,
    convertedContent, error, dragging,
    setSourceFile, setBeatmap, setDirection,
    setConverting, setConvertedContent, setError,
    setDragging, reset,
  } = useConverterStore()

  const handleFileDrop = useCallback(async (path: string) => {
    setError(null)
    setConvertedContent(null)
    setSourceFile(path)

    try {
      const { invoke } = await import('@tauri-apps/api/core')
      const result = await invoke('parse_file', { path })
      setBeatmap(result as any)
    } catch (e: any) {
      setError(typeof e === 'string' ? e : e.message || 'Failed to parse file')
      setBeatmap(null)
    }
  }, [setSourceFile, setBeatmap, setConvertedContent, setError])

  const handleConvert = useCallback(async () => {
    if (!beatmap) return

    setConverting(true)
    setError(null)
    setConvertedContent(null)

    try {
      const { invoke } = await import('@tauri-apps/api/core')
      const result = await invoke('convert_beatmap', { beatmap })
      setConvertedContent(result as string)
    } catch (e: any) {
      setError(typeof e === 'string' ? e : e.message || 'Conversion failed')
    } finally {
      setConverting(false)
    }
  }, [beatmap, setConverting, setError, setConvertedContent])

  const handleDirectionChange = useCallback((dir: ConvertDirection) => {
    setDirection(dir)
    reset()
  }, [setDirection, reset])

  return (
    <div
      class="h-full flex flex-col"
      onDragOver={(e) => { e.preventDefault(); setDragging(true) }}
      onDragLeave={(e) => { e.preventDefault(); setDragging(false) }}
      onDrop={(e) => {
        e.preventDefault()
        setDragging(false)
        const file = e.dataTransfer?.files?.[0]
        if (!file) return
        handleFileDrop(file.path)
      }}
    >
      <Header direction={direction} onDirectionChange={handleDirectionChange} />

      <main class="flex-1 flex flex-col items-center justify-center p-8 gap-6 overflow-auto">
        {!beatmap && (
          <DropZone
            dragging={dragging}
            onFileSelected={handleFileDrop}
            direction={direction}
          />
        )}

        {error && (
          <div class="bg-red-900/30 border border-red-800/50 rounded-lg px-5 py-3 text-red-300 text-sm max-w-lg animate-fade-in">
            {error}
          </div>
        )}

        {beatmap && (
          <ConvertPanel
            beatmap={beatmap}
            isConverting={isConverting}
            convertedContent={convertedContent}
            onConvert={handleConvert}
            onReset={reset}
          />
        )}
      </main>

      <footer class="px-6 py-3 border-t border-surface-800 text-center text-xs text-surface-500">
        Henkan v0.1.0 — osu!mania ↔ Etterna converter
      </footer>
    </div>
  )
}

export default App
