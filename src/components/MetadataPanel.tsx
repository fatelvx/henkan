import type { Beatmap, ExportConfig } from '../types/beatmap'
import { FilePicker } from './FilePicker'

interface Props {
  beatmap: Beatmap
  config: ExportConfig
  mediaUrls: { audio: string | null; background: string | null; banner: string | null }
  tapCount: number
  holdCount: number
  isConverting: boolean
  exportPath: string | null
  onUpdateConfig: (partial: Partial<ExportConfig>) => void
  onChangeFile: (field: string, current: string | null) => void
  onConvert: () => void
  onReset: () => void
}

export function MetadataPanel({
  beatmap, config, mediaUrls, tapCount, holdCount,
  isConverting, exportPath,
  onUpdateConfig, onChangeFile, onConvert, onReset,
}: Props) {
  const bpm = beatmap.timing_points
    .filter(tp => tp.uninherited && tp.beat_length > 0)
    .map(tp => (60_000 / tp.beat_length).toFixed(1))
    .join(', ')

  const isOsu = beatmap.source_format === 'OsuMania'
  const targetExt = isOsu ? '.sm' : '.osu'

  return (
    <div class="w-full max-w-xl space-y-4 animate-slide-up">
      {/* Stats row */}
      <div class="flex items-center gap-3 text-xs text-surface-400 flex-wrap">
        <span class="px-2 py-1 rounded bg-white/5 backdrop-blur">{beatmap.keys}K</span>
        <span class="px-2 py-1 rounded bg-white/5 backdrop-blur">{tapCount + holdCount} notes</span>
        <span class="px-2 py-1 rounded bg-white/5 backdrop-blur">BPM {bpm || '—'}</span>
        <span class="px-2 py-1 rounded bg-white/5 backdrop-blur">{Math.floor(beatmap.duration_ms / 1000 / 60)}:{(beatmap.duration_ms / 1000 % 60).toFixed(0).padStart(2, '0')}</span>
        <span class="ml-auto text-surface-500">{isOsu ? 'osu!mania' : 'StepMania'}</span>
      </div>

      {/* Metadata editor */}
      <div class="grid grid-cols-2 gap-3">
        <Field label="Title" value={config.title} onChange={v => onUpdateConfig({ title: v })} />
        <Field label="Artist" value={config.artist} onChange={v => onUpdateConfig({ artist: v })} />
        <Field label="Mapper" value={config.creator} onChange={v => onUpdateConfig({ creator: v })} />
        <Field label="Difficulty" value={config.difficulty_name} onChange={v => onUpdateConfig({ difficulty_name: v })} />
      </div>

      {/* File pickers */}
      <div class="space-y-1.5">
        <FilePicker
          label="Audio"
          value={config.audio_filename}
          onPick={() => onChangeFile('audio', config.audio_filename)}
        />
        <FilePicker
          label="Background"
          value={config.background_filename}
          hasPreview={!!mediaUrls.background}
          onPick={() => onChangeFile('background', config.background_filename)}
          onClear={() => onUpdateConfig({ background_filename: null })}
        />
        <FilePicker
          label="Banner"
          value={config.banner_filename}
          hasPreview={!!mediaUrls.banner}
          onPick={() => onChangeFile('banner', config.banner_filename)}
          onClear={() => onUpdateConfig({ banner_filename: null })}
        />
        <FilePicker
          label="CD Title"
          value={config.cdtitle_filename}
          onPick={() => onChangeFile('cdtitle', config.cdtitle_filename)}
          onClear={() => onUpdateConfig({ cdtitle_filename: null })}
        />
      </div>

      {/* Actions */}
      <div class="flex items-center gap-3 pt-1">
        <button
          onClick={onConvert}
          disabled={isConverting}
          class={`
            flex-1 px-6 py-3 rounded-xl font-medium text-sm
            transition-all duration-200 ease-out
            ${isConverting
              ? 'bg-accent/50 text-white/70 cursor-wait'
              : 'bg-accent text-white hover:bg-accent-hover active:scale-[0.98] shadow-lg shadow-accent/25 backdrop-blur'
            }
          `}
        >
          {isConverting ? (
            <span class="flex items-center justify-center gap-2">
              <svg class="w-4 h-4 animate-spin" viewBox="0 0 24 24">
                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" fill="none" />
                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
              </svg>
              Converting...
            </span>
          ) : (
            `Convert & Export → ${targetExt}`
          )}
        </button>
        <button
          onClick={onReset}
          class="px-4 py-3 rounded-xl text-surface-400 hover:text-surface-200 hover:bg-white/5 transition-all text-sm"
        >
          New file
        </button>
      </div>

      {/* Success */}
      {exportPath && (
        <div class="bg-emerald-900/30 backdrop-blur border border-emerald-800/40 rounded-xl px-5 py-4 animate-fade-in">
          <p class="text-emerald-300 text-sm font-medium mb-1">Exported successfully</p>
          <p class="text-emerald-400/60 text-xs font-mono break-all">{exportPath}</p>
        </div>
      )}
    </div>
  )
}

function Field({ label, value, onChange }: { label: string; value: string; onChange: (v: string) => void }) {
  return (
    <label class="flex flex-col gap-0.5">
      <span class="text-xs text-surface-500 ml-1">{label}</span>
      <input
        value={value}
        onChange={e => onChange(e.target.value)}
        class="w-full bg-white/5 backdrop-blur border border-white/10 rounded-lg px-3 py-2 text-sm text-surface-200
               placeholder-surface-600 outline-none transition-colors
               focus:border-accent/50 focus:bg-accent/5"
      />
    </label>
  )
}
