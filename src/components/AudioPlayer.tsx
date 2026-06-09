import { useRef, useState, useCallback } from 'react'

interface Props {
  audioUrl: string
}

export function AudioPlayer({ audioUrl }: Props) {
  const ref = useRef<HTMLAudioElement>(null)
  const [playing, setPlaying] = useState(false)
  const [muted, setMuted] = useState(true)
  const [current, setCurrent] = useState(0)
  const [duration, setDuration] = useState(0)

  const toggle = useCallback(() => {
    const el = ref.current
    if (!el) return
    if (playing) { el.pause(); setPlaying(false) }
    else { el.play().then(() => setPlaying(true)).catch(() => {}) }
  }, [playing])

  const toggleMute = useCallback(() => {
    if (ref.current) ref.current.muted = !muted
    setMuted(m => !m)
  }, [muted])

  const fmt = (s: number) => {
    const m = Math.floor(s / 60)
    const sec = Math.floor(s % 60)
    return `${m}:${sec.toString().padStart(2, '0')}`
  }

  return (
    <div class="shrink-0 px-6 py-2.5 border-t border-white/5 bg-black/30 backdrop-blur-md flex items-center gap-3">
      <audio
        ref={ref}
        src={audioUrl}
        preload="metadata"
        muted={muted}
        onLoadedMetadata={() => setDuration(ref.current?.duration ?? 0)}
        onTimeUpdate={() => setCurrent(ref.current?.currentTime ?? 0)}
        onEnded={() => setPlaying(false)}
      />

      <button
        onClick={toggle}
        class="w-8 h-8 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center transition-colors shrink-0"
      >
        {playing ? (
          <svg class="w-3.5 h-3.5 text-white" fill="currentColor" viewBox="0 0 24 24">
            <rect x="6" y="4" width="4" height="16" rx="1" /><rect x="14" y="4" width="4" height="16" rx="1" />
          </svg>
        ) : (
          <svg class="w-3.5 h-3.5 text-white ml-0.5" fill="currentColor" viewBox="0 0 24 24">
            <path d="M8 5v14l11-7z" />
          </svg>
        )}
      </button>

      <span class="text-xs text-surface-400 tabular-nums w-16 shrink-0">{fmt(current)} / {fmt(duration)}</span>

      <div class="flex-1 h-1 bg-white/10 rounded-full overflow-hidden cursor-pointer"
        onClick={(e) => {
          const el = ref.current
          if (!el || !duration) return
          const rect = e.currentTarget.getBoundingClientRect()
          const pct = (e.clientX - rect.left) / rect.width
          el.currentTime = pct * duration
        }}
      >
        <div
          class="h-full bg-accent/70 rounded-full transition-all duration-100"
          style={{ width: `${duration ? (current / duration) * 100 : 0}%` }}
        />
      </div>

      <button
        onClick={toggleMute}
        class="w-8 h-8 rounded-full bg-white/5 hover:bg-white/15 flex items-center justify-center transition-colors shrink-0"
        title={muted ? 'Unmute' : 'Mute'}
      >
        {muted ? (
          <svg class="w-4 h-4 text-surface-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
            <path stroke-linecap="round" stroke-linejoin="round" d="M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z" />
            <path stroke-linecap="round" stroke-linejoin="round" d="M17 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2" />
          </svg>
        ) : (
          <svg class="w-4 h-4 text-surface-200" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
            <path stroke-linecap="round" stroke-linejoin="round" d="M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z" />
            <path stroke-linecap="round" stroke-linejoin="round" d="M17.657 16.657A8 8 0 0017.657 7.343m-2.829 2.828a4 4 0 010 5.657" />
          </svg>
        )}
      </button>
    </div>
  )
}
