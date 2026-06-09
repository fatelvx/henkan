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
  banner_filename: string | null
  source_dir: string
  timing_points: TimingPoint[]
  sv_events: SVEvent[]
  preview_time: number
  lead_in_ms: number
  keys: number
  notes: Note[]
  duration_ms: number
  source_format: SourceFormat
}

export interface ExportConfig {
  title: string
  artist: string
  creator: string
  difficulty_name: string
  source: string
  tags: string
  audio_filename: string
  background_filename: string | null
  banner_filename: string | null
  cdtitle_filename: string | null
}

export type ConvertDirection = 'osu-to-etterna' | 'etterna-to-osu'
