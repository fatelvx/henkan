export type SourceFormat = 'OsuMania' | 'Etterna'

export interface Note {
  time_ms: number
  column: number
  hold: boolean
  hold_end_ms: number | null
}

export interface TimingPoint {
  time_ms: number
  beat_length: number
  meter: number
  uninherited: boolean
}

export interface SVEvent {
  time_ms: number
  multiplier: number
}

export interface Beatmap {
  title: string
  artist: string
  creator: string
  difficulty_name: string
  source: string
  tags: string
  audio_filename: string
  background_filename: string | null
  timing_points: TimingPoint[]
  sv_events: SVEvent[]
  preview_time: number
  lead_in_ms: number
  keys: number
  notes: Note[]
  source_format: SourceFormat
}

export type ConvertDirection = 'osu-to-etterna' | 'etterna-to-osu'

export interface ConversionResult {
  content: string
  filename: string
}
