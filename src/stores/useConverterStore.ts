import { create } from 'zustand'
import type { Beatmap, ConvertDirection } from '../types/beatmap'

interface ConverterState {
  sourceFile: string | null
  beatmap: Beatmap | null
  direction: ConvertDirection
  isConverting: boolean
  convertedContent: string | null
  error: string | null
  dragging: boolean

  setSourceFile: (path: string | null) => void
  setBeatmap: (beatmap: Beatmap | null) => void
  setDirection: (dir: ConvertDirection) => void
  setConverting: (v: boolean) => void
  setConvertedContent: (c: string | null) => void
  setError: (e: string | null) => void
  setDragging: (d: boolean) => void
  reset: () => void
}

export const useConverterStore = create<ConverterState>((set) => ({
  sourceFile: null,
  beatmap: null,
  direction: 'osu-to-etterna',
  isConverting: false,
  convertedContent: null,
  error: null,
  dragging: false,

  setSourceFile: (path) => set({ sourceFile: path }),
  setBeatmap: (beatmap) => set({ beatmap }),
  setDirection: (dir) => set({ direction: dir }),
  setConverting: (v) => set({ isConverting: v }),
  setConvertedContent: (c) => set({ convertedContent: c }),
  setError: (e) => set({ error: e }),
  setDragging: (d) => set({ dragging: d }),
  reset: () => set({
    sourceFile: null,
    beatmap: null,
    convertedContent: null,
    error: null,
    isConverting: false,
  }),
}))
