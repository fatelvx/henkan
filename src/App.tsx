import { useCallback, useEffect } from 'react'
import { useConverterStore } from './stores/useConverterStore'
import { ErrorBoundary } from './components/ErrorBoundary'
import { Header } from './components/Header'
import { DropZone } from './components/DropZone'
import { MetadataPanel } from './components/MetadataPanel'
import { AudioPlayer } from './components/AudioPlayer'
import type { Beatmap, ConvertDirection } from './types/beatmap'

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

      // resolve media URLs
      const { convertFileSrc } = await import('@tauri-apps/api/core')
      const media: { audio: string | null; background: string | null; banner: string | null } = {
        audio: null, background: null, banner: null,
      }

      if (result.audio_filename) {
        try {
          const p = await invoke<string>('resolve_file', {
            sourceDir: result.source_dir,
            filename: result.audio_filename,
          })
          media.audio = convertFileSrc(p, 'asset')
        } catch { /* ignore */ }
      }
      if (result.background_filename) {
        try {
          const p = await invoke<string>('resolve_file', {
            sourceDir: result.source_dir,
            filename: result.background_filename,
          })
          media.background = convertFileSrc(p, 'asset')
        } catch { /* ignore */ }
      }
      if (result.banner_filename) {
        try {
          const p = await invoke<string>('resolve_file', {
            sourceDir: result.source_dir,
            filename: result.banner_filename,
          })
          media.banner = convertFileSrc(p, 'asset')
        } catch { /* ignore */ }
      }
      setMediaUrls(media)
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
        const { convertFileSrc } = await import('@tauri-apps/api/core')
        const url = convertFileSrc(selected, 'asset')
        if (field === 'audio') {
          useConverterStore.getState().updateConfig({ audio_filename: selected })
          useConverterStore.getState().setMediaUrls({ ...mediaUrls, audio: url })
        } else if (field === 'background') {
          useConverterStore.getState().updateConfig({ background_filename: selected })
          useConverterStore.getState().setMediaUrls({ ...mediaUrls, background: url })
        } else if (field === 'banner') {
          useConverterStore.getState().updateConfig({ banner_filename: selected })
          useConverterStore.getState().setMediaUrls({ ...mediaUrls, banner: url })
        } else if (field === 'cdtitle') {
          useConverterStore.getState().updateConfig({ cdtitle_filename: selected })
        }
      }
    } catch { /* ignore */ }
  }, [mediaUrls])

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
        {/* Background layer */}
        {mediaUrls.background && (
          <div class="absolute inset-0 -z-10 overflow-hidden">
            <div
              class="w-full h-full bg-cover bg-center animate-[zoom_20s_ease-in-out_infinite_alternate]"
              style={{
                backgroundImage: `url(${mediaUrls.background})`,
                filter: 'blur(40px) brightness(0.3)',
                transform: 'scale(1.15)',
              }}
            />
          </div>
        )}
        {!mediaUrls.background && (
          <div class="absolute inset-0 -z-10 bg-surface-950" />
        )}

        {/* Content */}
        <div class="relative z-10 flex flex-col h-full">
          <Header direction={direction} onDirectionChange={handleDirectionChange} />

          <main class="flex-1 flex flex-col items-center justify-center p-6 gap-5 overflow-auto">
            {!beatmap && (
              <DropZone
                dragging={dragging}
                onFileSelected={handleFileDrop}
                direction={direction}
              />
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

          {beatmap && mediaUrls.audio && (
            <AudioPlayer audioUrl={mediaUrls.audio} />
          )}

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
