import { create } from 'zustand'
import type { Beatmap, ConvertDirection, ExportConfig } from '../types/beatmap'

interface MediaUrls {
  audio: string | null
  background: string | null
  banner: string | null
}

interface ConverterState {
  sourceFile: string | null
  beatmap: Beatmap | null
  direction: ConvertDirection
  mediaUrls: MediaUrls

  // export config (editable)
  config: ExportConfig

  isConverting: boolean
  convertedContent: string | null
  exportPath: string | null
  error: string | null
  dragging: boolean

  setSourceFile: (path: string | null) => void
  setBeatmap: (beatmap: Beatmap | null) => void
  setDirection: (dir: ConvertDirection) => void
  setMediaUrls: (urls: MediaUrls) => void
  updateConfig: (partial: Partial<ExportConfig>) => void
  setConverting: (v: boolean) => void
  setConvertedContent: (c: string | null) => void
  setExportPath: (p: string | null) => void
  setError: (e: string | null) => void
  setDragging: (d: boolean) => void
  reset: () => void
}

function buildConfig(beatmap: Beatmap | null): ExportConfig {
  if (!beatmap) {
    return {
      title: '', artist: '', creator: '', difficulty_name: '',
      source: '', tags: '', audio_filename: '',
      background_filename: null, banner_filename: null, cdtitle_filename: null,
    }
  }
  return {
    title: beatmap.title,
    artist: beatmap.artist,
    creator: beatmap.creator,
    difficulty_name: beatmap.difficulty_name,
    source: beatmap.source,
    tags: beatmap.tags,
    audio_filename: beatmap.audio_filename,
    background_filename: beatmap.background_filename,
    banner_filename: beatmap.banner_filename,
    cdtitle_filename: null,
  }
}

export const useConverterStore = create<ConverterState>((set) => ({
  sourceFile: null,
  beatmap: null,
  direction: 'osu-to-etterna',
  mediaUrls: { audio: null, background: null, banner: null },
  config: buildConfig(null),
  isConverting: false,
  convertedContent: null,
  exportPath: null,
  error: null,
  dragging: false,

  setSourceFile: (path) => set({ sourceFile: path }),
  setBeatmap: (beatmap) => set({ beatmap, config: buildConfig(beatmap) }),
  setDirection: (dir) => set({ direction: dir }),
  setMediaUrls: (urls) => set({ mediaUrls: urls }),
  updateConfig: (partial) => set((s) => ({ config: { ...s.config, ...partial } })),
  setConverting: (v) => set({ isConverting: v }),
  setConvertedContent: (c) => set({ convertedContent: c }),
  setExportPath: (p) => set({ exportPath: p }),
  setError: (e) => set({ error: e }),
  setDragging: (d) => set({ dragging: d }),
  reset: () => set({
    sourceFile: null, beatmap: null, convertedContent: null,
    exportPath: null, error: null, isConverting: false,
    config: buildConfig(null),
    mediaUrls: { audio: null, background: null, banner: null },
  }),
}))
