import { useRef, useCallback } from 'react'
import type { ConvertDirection } from '../types/beatmap'

interface DropZoneProps {
  dragging: boolean
  onFileSelected: (path: string) => void
  direction: ConvertDirection
}

export function DropZone({ dragging, onFileSelected }: DropZoneProps) {
  const inputRef = useRef<HTMLInputElement>(null)

  const handleClick = useCallback(async () => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog')
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: 'Beatmap Files',
            extensions: ['osu', 'osz', 'sm', 'ssc'],
          },
        ],
      })
      if (selected) {
        onFileSelected(selected)
      }
    } catch {
      inputRef.current?.click()
    }
  }, [onFileSelected])

  return (
    <div
      onClick={handleClick}
      class={`
        relative w-full max-w-lg cursor-pointer rounded-2xl border-2 border-dashed
        backdrop-blur-sm transition-all duration-300 ease-out
        ${dragging
          ? 'border-accent bg-accent/10 scale-[1.02] animate-pulse-glow'
          : 'border-white/10 bg-white/[0.03] hover:border-white/20 hover:bg-white/[0.06]'
        }
      `}
    >
      <input
        ref={inputRef}
        type="file"
        accept=".osu,.osz,.sm,.ssc"
        class="hidden"
        onChange={(e) => {
          const file = e.target.files?.[0]
          if (file) onFileSelected(file.path)
        }}
      />

      <div class="flex flex-col items-center gap-4 py-16 px-8">
        <div class={`w-16 h-16 rounded-2xl flex items-center justify-center transition-all duration-300 ${
          dragging ? 'bg-accent/20 scale-110' : 'bg-white/5'
        }`}>
          <svg
            class={`w-8 h-8 transition-colors duration-300 ${
              dragging ? 'text-accent' : 'text-surface-400'
            }`}
            fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5"
          >
            <path
              stroke-linecap="round" stroke-linejoin="round"
              d="M3 16.5v2.25A2.25 2.25 0 005.25 21h13.5A2.25 2.25 0 0021 18.75V16.5m-13.5-9L12 3m0 0l4.5 4.5M12 3v13.5"
            />
          </svg>
        </div>

        <div class="text-center">
          <p class="text-lg font-medium text-surface-200">
            {dragging ? 'Drop your file here' : 'Drop a beatmap file'}
          </p>
          <p class="text-sm text-surface-500 mt-1">
            or click to browse &mdash; .osu, .osz, .sm, .ssc
          </p>
        </div>

        <div class="flex items-center gap-3 text-xs text-surface-600">
          <span class="px-2 py-1 rounded bg-white/5">osu!mania</span>
          <span class="text-surface-700">&harr;</span>
          <span class="px-2 py-1 rounded bg-white/5">Etterna / StepMania</span>
        </div>
      </div>
    </div>
  )
}
