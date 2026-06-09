interface Props {
  label: string
  value: string | null
  hasPreview?: boolean
  onPick: () => void
  onClear?: () => void
}

export function FilePicker({ label, value, hasPreview, onPick, onClear }: Props) {
  const short = value
    ? value.split('/').pop()?.split('\\').pop() || value
    : 'auto'

  return (
    <div class="flex items-center gap-2 text-sm">
      <span class="text-xs text-surface-500 w-20 shrink-0">{label}</span>
      <button
        onClick={onPick}
        class="flex-1 flex items-center gap-2 bg-white/5 backdrop-blur border border-white/10 rounded-lg px-3 py-1.5
               text-surface-400 hover:text-surface-200 hover:border-white/20 transition-colors text-left truncate"
      >
        {hasPreview && (
          <span class="w-1.5 h-1.5 rounded-full bg-emerald-500 shrink-0" />
          )}
        <span class="truncate">{short}</span>
        <svg class="w-3 h-3 ml-auto shrink-0 opacity-50" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
          <path stroke-linecap="round" stroke-linejoin="round" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
        </svg>
      </button>
      {onClear && value && (
        <button onClick={onClear} class="text-surface-600 hover:text-surface-400 transition-colors">
          <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      )}
    </div>
  )
}
