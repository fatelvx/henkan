import type { ConvertDirection } from '../types/beatmap'

interface HeaderProps {
  direction: ConvertDirection
  onDirectionChange: (dir: ConvertDirection) => void
}

export function Header({ direction, onDirectionChange }: HeaderProps) {
  return (
    <header class="px-6 py-4 border-b border-surface-800 flex items-center justify-between shrink-0 animate-fade-in">
      <div class="flex items-center gap-3">
        <div class="w-8 h-8 rounded-lg bg-gradient-to-br from-accent to-purple-600 flex items-center justify-center text-white font-bold text-sm">
          H
        </div>
        <span class="text-lg font-semibold tracking-tight">Henkan</span>
      </div>

      <div class="flex items-center gap-2 bg-surface-900 rounded-lg p-1 border border-surface-700">
        <button
          onClick={() => onDirectionChange('osu-to-etterna')}
          class={`px-4 py-1.5 rounded-md text-sm font-medium transition-all duration-200 ${
            direction === 'osu-to-etterna'
              ? 'bg-accent text-white shadow-lg shadow-accent/20'
              : 'text-surface-400 hover:text-surface-200'
          }`}
        >
          .osu → .sm
        </button>
        <button
          onClick={() => onDirectionChange('etterna-to-osu')}
          class={`px-4 py-1.5 rounded-md text-sm font-medium transition-all duration-200 ${
            direction === 'etterna-to-osu'
              ? 'bg-accent text-white shadow-lg shadow-accent/20'
              : 'text-surface-400 hover:text-surface-200'
          }`}
        >
          .sm → .osu
        </button>
      </div>
    </header>
  )
}
