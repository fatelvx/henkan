import { useCallback } from 'react'
import { useConverterStore } from './stores/useConverterStore'
import { ErrorBoundary } from './components/ErrorBoundary'
import { Header } from './components/Header'
import { DropZone } from './components/DropZone'
import { MetadataPanel } from './components/MetadataPanel'
import { AudioPlayer } from './components/AudioPlayer'
import type { Beatmap, ConvertDirection } from './types/beatmap'

async function loadMediaAsDataUrl(sourceDir: string, filename: string | null): Promise<string | null> {
  if (!filename) return null
  try {
    const { invoke } = await import('@tauri-apps/api/core')
    const resolved = await invoke<string>('resolve_file', { sourceDir, filename })
    return await invoke<string>('read_file_as_data_url', { path: resolved })
  } catch {
    return null
  }
}

function App() {
  const {
    sourceFile, beatmap, direction, config, mediaUrls,
    isConverting, convertedContent, exportPath, error, dragging,
    setSourceFile, setBeatmap, setDirection, setMediaUrls,
    setConverting, setConvertedContent, setExportPath,
    setError, setDragging, reset,
  } = useConverterStore()

  const handleFileDrop = useCallback(async (path: string) => {
    setError(null)
    setConvertedContent(null)
    setExportPath(null)
    setSourceFile(path)

    try {
      const { invoke } = await import('@tauri-apps/api/core')
      const result = await invoke<Beatmap>('parse_file', { path })
      setBeatmap(result as any)

      const [audio, bg, banner] = await Promise.all([
        loadMediaAsDataUrl(result.source_dir, result.audio_filename),
        loadMediaAsDataUrl(result.source_dir, result.background_filename),
        loadMediaAsDataUrl(result.source_dir, result.banner_filename),
      ])
      setMediaUrls({ audio, background: bg, banner })
    } catch (e: any) {
      setError(typeof e === 'string' ? e : e.message || 'Failed to parse file')
      setBeatmap(null)
    }
  }, [setSourceFile, setBeatmap, setMediaUrls, setConvertedContent, setExportPath, setError])

  const handleConvert = useCallback(async () => {
    if (!beatmap) return
    setConverting(true)
    setError(null)
    setConvertedContent(null)
    setExportPath(null)

    try {
      const { invoke } = await import('@tauri-apps/api/core')
      const { save } = await import('@tauri-apps/plugin-dialog')

      const content = await invoke<string>('convert_beatmap', { beatmap })

      const exportDir = await save({
        title: 'Choose export folder',
        defaultPath: `${config.artist} - ${config.title} (${config.creator})`,
      })

      if (exportDir) {
        const result = await invoke<string>('export_beatmap', {
          beatmap,
          config,
          convertedContent: content,
          outputDir: exportDir,
        })
        setConvertedContent(content)
        setExportPath(result)
      }
    } catch (e: any) {
      setError(typeof e === 'string' ? e : e.message || 'Conversion failed')
    } finally {
      setConverting(false)
    }
  }, [beatmap, config, setConverting, setError, setConvertedContent, setExportPath])

  const handleDirectionChange = useCallback((dir: ConvertDirection) => {
    setDirection(dir)
    reset()
  }, [setDirection, reset])

  const handleChangeFile = useCallback(async (field: string, _current: string | null) => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog')
      const selected = await open({
        multiple: false,
        filters: [
          { name: 'Media files', extensions: ['mp3', 'ogg', 'wav', 'jpg', 'jpeg', 'png', 'gif'] },
        ],
      })
      if (selected) {
        const { invoke } = await import('@tauri-apps/api/core')
        const url = await invoke<string>('read_file_as_data_url', { path: selected })
        const key = field === 'cdtitle' ? 'cdtitle_filename' : `${field}_filename`
        const store = useConverterStore.getState()
        store.updateConfig({ [key]: selected })
        if (field !== 'cdtitle') {
          store.setMediaUrls({ ...store.mediaUrls, [field]: url })
        }
      }
    } catch { /* ignore */ }
  }, [])

  const tapCount = beatmap?.notes.filter(n => !n.hold).length ?? 0
  const holdCount = beatmap?.notes.filter(n => n.hold).length ?? 0

  return (
    <ErrorBoundary>
      <div
        class="h-full flex flex-col relative overflow-hidden"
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
        {mediaUrls.background && (
          <div class="absolute inset-0 -z-10 overflow-hidden">
            <div
              class="w-full h-full bg-cover bg-center animate-[zoom_20s_ease-in-out_infinite_alternate]"
              style={{
                backgroundImage: `url(${mediaUrls.background})`,
                filter: 'blur(15px) brightness(0.4)',
                transform: 'scale(1.15)',
              }}
            />
          </div>
        )}
        {!mediaUrls.background && (
          <div class="absolute inset-0 -z-10 bg-surface-950" />
        )}

        <div class="relative z-10 flex flex-col h-full">
          <Header direction={direction} onDirectionChange={handleDirectionChange} />

          <main class="flex-1 flex flex-col items-center justify-center p-6 gap-5 overflow-auto">
            {!beatmap && (
              <DropZone dragging={dragging} onFileSelected={handleFileDrop} direction={direction} />
            )}

            {error && (
              <div class="bg-red-900/40 backdrop-blur border border-red-800/50 rounded-xl px-5 py-3 text-red-300 text-sm max-w-lg animate-fade-in">
                {error}
              </div>
            )}

            {beatmap && (
              <MetadataPanel
                beatmap={beatmap}
                config={useConverterStore.getState().config}
                mediaUrls={mediaUrls}
                tapCount={tapCount}
                holdCount={holdCount}
                isConverting={isConverting}
                exportPath={exportPath}
                onUpdateConfig={(p) => useConverterStore.getState().updateConfig(p)}
                onChangeFile={handleChangeFile}
                onConvert={handleConvert}
                onReset={reset}
              />
            )}
          </main>

          {beatmap && mediaUrls.audio && <AudioPlayer audioUrl={mediaUrls.audio} />}

          {!beatmap && (
            <footer class="px-6 py-3 border-t border-surface-800/50 text-center text-xs text-surface-500">
              Henkan — osu!mania ↔ Etterna converter
            </footer>
          )}
        </div>
      </div>
    </ErrorBoundary>
  )
}

export default App
