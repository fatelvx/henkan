use crate::models::beatmap::Beatmap;
use crate::models::timing::TimingPoint;
use anyhow::Result;
use std::fmt::Write;

pub fn convert(beatmap: &Beatmap) -> Result<String> {
    let tps = &beatmap.timing_points;

    // compute beat shift so earliest note/timing-point lands at beat 0
    let offset = compute_offset(beatmap);
    let offset_ms = offset * 1000.0;
    let beat_shift = -ms_to_beat(offset_ms, tps);

    let mut out = String::new();

    // ── headers ──────────────────────────────────────────────
    writeln!(out, "#TITLE:{};", escape(&beatmap.title))?;
    writeln!(out, "#SUBTITLE:{};", escape(&beatmap.difficulty_name))?;
    writeln!(out, "#ARTIST:{};", escape(&beatmap.artist))?;
    writeln!(out, "#TITLETRANSLIT:{};", escape(&beatmap.title))?;
    writeln!(out, "#SUBTITLETRANSLIT:{};", escape(&beatmap.difficulty_name))?;
    writeln!(out, "#ARTISTTRANSLIT:{};", escape(&beatmap.artist))?;
    writeln!(out, "#GENRE:{};", escape(&beatmap.source))?;
    writeln!(out, "#CREDIT:{};", escape(&beatmap.creator))?;
    writeln!(out, "#MUSIC:{};", escape(&beatmap.audio_filename))?;

    if let Some(ref bg) = beatmap.background_filename {
        writeln!(out, "#BACKGROUND:{};", escape(bg))?;
    }
    if let Some(ref bn) = beatmap.banner_filename {
        writeln!(out, "#BANNER:{};", escape(bn))?;
    }
    if let Some(ref bn) = beatmap.background_filename {
        if beatmap.banner_filename.is_none() {
            writeln!(out, "#BANNER:{};", escape(bn))?;
        }
    }

    writeln!(out, "#OFFSET:{:.3};", offset)?;
    writeln!(out, "#SAMPLESTART:{:.3};", beatmap.preview_time / 1000.0)?;
    writeln!(out, "#SAMPLELENGTH:10.000;")?;
    writeln!(out, "#SELECTABLE:YES;")?;

    // ── BPMS ─────────────────────────────────────────────────
    let bpms = compute_bpms(beatmap, beat_shift);
    out.push_str("#BPMS:");
    for (i, &(b, bpm)) in bpms.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&format!("{:.3}={:.3}", b, bpm));
    }
    writeln!(out, ";")?;

    // ── STOPS ────────────────────────────────────────────────
    writeln!(out, "#STOPS:;")?;

    // ── BGCHANGES / FGCHANGES ────────────────────────────────
    writeln!(out, "#BGCHANGES:;")?;
    writeln!(out, "#FGCHANGES:;")?;

    // ── DISPLAYBPM ──────────────────────────────────────────
    // let Etterna auto-compute from BPMS data
    // omit if all BPMs are sane (Etterna will use BPMS min/max)

    // ── NOTES ────────────────────────────────────────────────
    let step_type = match beatmap.keys {
        4 => "dance-single",
        5 => "pump-single",
        7 => "kbx-single",
        8 => "dance-double",
        _ => "dance-single",
    };

    let diff_name = if beatmap.difficulty_name.is_empty() {
        "Converted"
    } else {
        &beatmap.difficulty_name
    };

    let meter = compute_meter(beatmap);
    writeln!(out, "#NOTES:")?;
    writeln!(out, "    {}:", step_type)?;
    writeln!(out, "    {}:", diff_name)?;
    writeln!(out, "    {}:", "Challenge")?;
    writeln!(out, "    {}:", meter)?;
    let radar = compute_radar_values(beatmap);
    writeln!(out, "    {:.3},{:.3},{:.3},{:.3},{:.3}:", radar.0, radar.1, radar.2, radar.3, radar.4)?;

    let measures = notes_to_measures(beatmap, beat_shift);
    out.push_str(&measures);
    writeln!(out, ";")?;

    Ok(out)
}

// ── helpers ─────────────────────────────────────────────────

fn escape(s: &str) -> String {
    s.replace(';', "\\;").replace('\n', " ").replace('\r', "")
}

fn compute_offset(beatmap: &Beatmap) -> f64 {
    // Etterna seeks to the OFFSET position when starting a song.
    // A positive offset causes it to skip the audio intro, so we
    // ensure OFFSET is always ≤ 0 by subtracting whole 4-beat measures.
    let first_tp = beatmap
        .timing_points
        .iter()
        .find(|tp| tp.uninherited && tp.beat_length > 0.0);

    if let Some(tp) = first_tp {
        let time = tp.time_ms;
        if time <= 0.0 {
            time / 1000.0
        } else {
            let measure_ms = tp.beat_length * 4.0;
            let n = (time / measure_ms).ceil();
            (time - n * measure_ms) / 1000.0
        }
    } else {
        let first_note = beatmap
            .notes
            .iter()
            .map(|n| n.time_ms)
            .fold(f64::MAX, f64::min);
        if first_note == f64::MAX || first_note == f64::INFINITY {
            0.0
        } else if first_note <= 0.0 {
            first_note / 1000.0
        } else {
            let measure_ms = 500.0 * 4.0; // 120 BPM fallback
            let n = (first_note / measure_ms).ceil();
            (first_note - n * measure_ms) / 1000.0
        }
    }
}

fn compute_bpms(beatmap: &Beatmap, beat_shift: f64) -> Vec<(f64, f64)> {
    let mut bpms = Vec::new();
    let tps = &beatmap.timing_points;

    if tps.is_empty() {
        return vec![(0.0, 120.0)];
    }

    for tp in tps {
        if tp.uninherited && tp.beat_length > 0.0 {
            let bpm = 60_000.0 / tp.beat_length;
            let beat = ms_to_beat(tp.time_ms, tps) + beat_shift;
            bpms.push((beat, bpm));
        }
    }

    if bpms.is_empty() {
        bpms.push((0.0, 120.0));
    }

    // force first BPM to beat 0 so Etterna has a defined tempo from the start
    if let Some(first) = bpms.first_mut() {
        first.0 = 0.0;
    }

    bpms
}

fn ms_to_beat(time_ms: f64, tps: &[TimingPoint]) -> f64 {
    if tps.is_empty() {
        return time_ms / 500.0;
    }

    let relevant: Vec<&TimingPoint> = tps.iter().filter(|tp| tp.uninherited && tp.beat_length > 0.0).collect();
    if relevant.is_empty() {
        return time_ms / 500.0;
    }

    if time_ms <= relevant[0].time_ms {
        let bpm = 60_000.0 / relevant[0].beat_length;
        return (time_ms - relevant[0].time_ms) * bpm / 60_000.0;
    }

    let mut beat = 0.0;

    for i in 0..relevant.len() - 1 {
        let cur = relevant[i];
        let next = relevant[i + 1];
        if time_ms <= next.time_ms {
            let dt = time_ms - cur.time_ms;
            let ppb = relevant[i].beat_length; // ms per beat
            beat += dt / ppb;
            return beat;
        }
        let dt = next.time_ms - cur.time_ms;
        beat += dt / cur.beat_length;
    }

    let last = relevant[relevant.len() - 1];
    let dt = time_ms - last.time_ms;
    beat += dt / last.beat_length;
    beat
}

fn compute_radar_values(beatmap: &Beatmap) -> (f64, f64, f64, f64, f64) {
    let dur = beatmap.duration_ms / 1000.0;
    if dur <= 0.0 || beatmap.notes.is_empty() {
        return (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    let taps = beatmap.notes.iter().filter(|n| !n.hold).count() as f64;

    let stream = (taps / dur / 12.0).max(0.0).min(1.0);

    let mut time_counts: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
    for note in &beatmap.notes {
        *time_counts.entry((note.time_ms * 100.0) as u64).or_default() += 1;
    }
    let simultaneous: f64 = time_counts.values().filter(|&&c| c >= 2).count() as f64;
    let total_slots = time_counts.len() as f64;
    let voltage = if total_slots > 0.0 { (simultaneous / total_slots * 2.0).max(0.0).min(1.0) } else { 0.0 };

    let hold_ms: f64 = beatmap.notes.iter()
        .filter_map(|n| n.hold_end_ms.map(|e| e - n.time_ms))
        .sum();
    let freeze = (hold_ms / beatmap.duration_ms).max(0.0).min(1.0);

    let air = (1.0 - taps / dur / 8.0).max(0.0).min(1.0);

    let chaos = ((stream + voltage + air + freeze) / 4.0).max(0.0).min(1.0);

    (stream, voltage, air, freeze, chaos)
}

fn compute_meter(beatmap: &Beatmap) -> u32 {
    let taps = beatmap.notes.iter().filter(|n| !n.hold).count() as f64;
    let dur = beatmap.duration_ms / 1000.0;
    if dur > 0.0 {
        (taps / dur / 2.0).round().max(1.0) as u32
    } else {
        1
    }
}

fn find_active_timing<'a>(time_ms: f64, tps: &'a [TimingPoint]) -> Option<&'a TimingPoint> {
    tps.iter()
        .filter(|tp| tp.uninherited && tp.beat_length > 0.0)
        .rfind(|tp| tp.time_ms <= time_ms)
        .or_else(|| tps.iter().find(|tp| tp.uninherited && tp.beat_length > 0.0))
}

fn notes_to_measures(beatmap: &Beatmap, beat_shift: f64) -> String {
    if beatmap.notes.is_empty() {
        return "0000\n".to_string();
    }

    let keys = beatmap.keys as usize;
    let tps = &beatmap.timing_points;
    let end = beatmap.notes.iter()
        .map(|n| n.hold_end_ms.unwrap_or(n.time_ms))
        .fold(0.0, f64::max) + 2000.0;

    let max_beat = ms_to_beat(end, tps) + beat_shift;
    let num_meas = (max_beat / 4.0).ceil() as usize;
    if num_meas == 0 { return "0000\n".to_string(); }

    // row-count per measure: detect snap from notes using the active timing point at each note's time
    // iterate from highest to lowest snap so we keep the finest resolution.
    // Uses integer grid-slot arithmetic for measure index (same as note placement).
    let mut rows_per_measure = vec![4usize; num_meas];
    for note in &beatmap.notes {
        if let Some(tp) = find_active_timing(note.time_ms, tps) {
            let bl = tp.beat_length;
            for snap in [48, 32, 24, 16, 12, 8, 6, 4] {
                let slot_ms = bl / snap as f64;
                let offset = note.time_ms - tp.time_ms;
                let grid_pos = (offset / slot_ms).round();
                let expected = tp.time_ms + grid_pos * slot_ms;
                if (expected - note.time_ms).abs() < 2.0 {
                    // Same grid-slot arithmetic as note placement — beats + beat_shift in slots
                    let shift_slots = (beat_shift * snap as f64).round() as i64;
                    let total_slots = grid_pos as i64 + shift_slots;
                    let mi = (total_slots / ((snap * 4) as i64)) as usize;
                    if mi < num_meas && (snap as usize) > rows_per_measure[mi] {
                        rows_per_measure[mi] = snap as usize;
                    }
                    break;
                }
            }
        } else {
            let b = ms_to_beat(note.time_ms, tps) + beat_shift;
            if b < 0.0 { continue; }
            let mi = (b / 4.0).floor() as usize;
            if mi >= num_meas { continue; }
            let bi = b - (mi as f64 * 4.0);
            for snap in [48, 32, 24, 16, 12, 8, 6, 4] {
                let snapped = (bi * snap as f64 / 4.0).round() / snap as f64 * 4.0;
                if (snapped - bi).abs() < 0.01 {
                    if (snap as usize) > rows_per_measure[mi] {
                        rows_per_measure[mi] = snap as usize;
                    }
                    break;
                }
            }
        }
    }

    // allocate measures
    let mut measures: Vec<Vec<Vec<char>>> = Vec::with_capacity(num_meas);
    for r in &rows_per_measure {
        let mut m = Vec::with_capacity(*r);
        for _ in 0..*r {
            m.push(vec!['0'; keys]);
        }
        measures.push(m);
    }

    // ── place all hold heads and tap notes ──
    for note in &beatmap.notes {
        let b = ms_to_beat(note.time_ms, tps) + beat_shift;
        if b < 0.0 { continue; }
        let mut mi = (b / 4.0).floor() as usize;
        if mi >= num_meas { continue; }

        let col = note.column as usize;
        let mut ri = if let Some(tp) = find_active_timing(note.time_ms, tps) {
            let nrows = rows_per_measure[mi];
            // Integer grid-slot arithmetic avoids float-rounding at measure boundaries.
            let slot_ms = tp.beat_length / nrows as f64;
            let slots_from_tp = ((note.time_ms - tp.time_ms) / slot_ms).round() as i64;
            let slots_per_measure = (nrows * 4) as i64;
            let shift_slots = (beat_shift * nrows as f64).round() as i64;
            let total_slots = slots_from_tp + shift_slots;

            if total_slots >= 0 {
                let mi_from_slots = (total_slots / slots_per_measure) as usize;
                let ri_from_slots = (total_slots % slots_per_measure) as usize / 4;
                if mi_from_slots < num_meas && mi_from_slots != mi {
                    // Slots-based and beat-based measures differ — use slots-based position
                    mi = mi_from_slots;
                    let actual_nrows = rows_per_measure[mi];
                    ri_from_slots.min(actual_nrows - 1)
                } else {
                    ri_from_slots.min(nrows - 1)
                }
            } else {
                0
            }
        } else {
            // no timing point — fallback to beat-based with floor
            let nrows = rows_per_measure[mi];
            let bi = b - (mi as f64 * 4.0);
            ((bi / 4.0) * nrows as f64).floor() as usize
        };

        let nrows = measures[mi].len();
        if ri >= nrows { ri = nrows - 1; }
        if note.hold {
            measures[mi][ri][col] = '2';
        } else {
            measures[mi][ri][col] = '1';
        }
    }

    // place hold tails (overwrites any '1'/'2' at the same position since
    // in SM a hold-release '3' is the only character needed at that time)
    for note in &beatmap.notes {
        if let Some(end) = note.hold_end_ms {
            let eb = ms_to_beat(end, tps) + beat_shift;
            if eb < 0.0 { continue; }
            let mut emi = (eb / 4.0).floor() as usize;
            if emi >= num_meas { continue; }

            let col = note.column as usize;
            let mut eri = if let Some(tp) = find_active_timing(end, tps) {
                let nrows = rows_per_measure[emi];
                let slot_ms = tp.beat_length / nrows as f64;
                let slots_from_tp = ((end - tp.time_ms) / slot_ms).round() as i64;
                let slots_per_measure = (nrows * 4) as i64;
                let shift_slots = (beat_shift * nrows as f64).round() as i64;
                let total_slots = slots_from_tp + shift_slots;
                if total_slots >= 0 {
                    let mi_from_slots = (total_slots / slots_per_measure) as usize;
                    let ri_from_slots = (total_slots % slots_per_measure) as usize / 4;
                    if mi_from_slots < num_meas && mi_from_slots != emi {
                        emi = mi_from_slots;
                        let actual_nrows = rows_per_measure[emi];
                        ri_from_slots.min(actual_nrows - 1)
                    } else {
                        ri_from_slots.min(nrows - 1)
                    }
                } else {
                    0
                }
            } else {
                let nrows = rows_per_measure[emi];
                let ebi = eb - (emi as f64 * 4.0);
                ((ebi / 4.0) * nrows as f64).floor() as usize
            };

            let nrows = measures[emi].len();
            if eri >= nrows { eri = nrows - 1; }
            if eri < measures[emi].len() && col < measures[emi][eri].len() {
                measures[emi][eri][col] = '3';
            }
        }
    }

    // render
    let mut out = String::new();
    for (i, m) in measures.iter().enumerate() {
        for row in m {
            let line: String = row.iter().collect();
            out.push_str(&line);
            out.push('\n');
        }
        if i < num_meas - 1 {
            out.push_str(",\n");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::osu::parse_osu;


    #[test]
    fn test_converter_output() {
        let osu = r#"osu file format v14

[General]
AudioFilename: audio.mp3
Mode: 3

[Metadata]
Title:Test Song
Artist:Test Artist
Creator:Mapper
Version:4K Normal
Source:

[Difficulty]
CircleSize:4

[TimingPoints]
0,500,4,0,0,100,1,0

[HitObjects]
64,192,1000,1,0,0:0:0:0:
192,192,1500,1,0,0:0:0:0:
320,192,2000,1,0,0:0:0:0:
448,192,2500,1,0,0:0:0:0:
64,192,3000,128,0,4500:0:0:0:0:
"#;
        let bm = parse_osu(osu).unwrap();
        assert_eq!(bm.notes.len(), 5);
        assert_eq!(bm.keys, 4);
        let sm = convert(&bm).unwrap();
        assert!(sm.contains("1"));   // contains tap notes
        assert!(sm.contains("2"));   // contains hold head
        assert!(sm.contains("3"));   // contains hold tail
        assert!(sm.contains("dance-single"));
        assert!(sm.contains("4K Normal"));
        assert!(sm.lines().any(|l| l.starts_with('1') || l.contains("1")), "no tap note row found");
        assert!(sm.lines().any(|l| l.starts_with('2')), "no hold head found");
        assert!(sm.lines().any(|l| l.starts_with('3')), "no hold tail found");
        println!("=== SM OUTPUT ===\n{}", sm);
    }

    #[test]
    fn test_roundtrip_osu_to_sm() {
        // parse .osu, convert to .sm, then re-parse the .sm
        let osu = r#"osu file format v14

[General]
AudioFilename: audio.mp3
Mode: 3

[Metadata]
Title:Test Song
Artist:Test Artist
Creator:Mapper
Version:4K Normal
Source:

[Difficulty]
CircleSize:4

[TimingPoints]
0,500,4,0,0,100,1,0

[HitObjects]
64,192,1000,1,0,0:0:0:0:
192,192,1500,1,0,0:0:0:0:
320,192,2000,1,0,0:0:0:0:
448,192,2500,1,0,0:0:0:0:
64,192,3000,128,0,4500:0:0:0:0:
"#;
        let bm = parse_osu(osu).unwrap();
        let sm = convert(&bm).unwrap();
        let reparsed = crate::parsers::etterna::parse_sm(&sm).unwrap();
        assert_eq!(reparsed.notes.len(), bm.notes.len(),
            "roundtrip note count mismatch: {} vs {}",
            reparsed.notes.len(), bm.notes.len());
        // BPM should match
        assert!((reparsed.timing_points[0].bpm() - 120.0).abs() < 1.0,
            "roundtrip bpm mismatch: {}", reparsed.timing_points[0].bpm());
    }

    #[test]
    fn test_roundtrip_notes_before_tp() {
        let osu = r#"osu file format v14

[General]
AudioFilename: audio.mp3
Mode: 3

[Metadata]
Title:Haunted
Artist:laura les
Creator:Mapper
Version:4K Hard
Source:

[Difficulty]
CircleSize:4

[TimingPoints]
752,388.6,4,0,0,100,1,0

[HitObjects]
64,192,169,1,0,0:0:0:0:
192,192,363,1,0,0:0:0:0:
320,192,557,1,0,0:0:0:0:
448,192,751,1,0,0:0:0:0:
64,192,945,1,0,0:0:0:0:
192,192,1139,1,0,0:0:0:0:
320,192,1333,1,0,0:0:0:0:
448,192,1527,1,0,0:0:0:0:
"#;
        let bm = parse_osu(osu).unwrap();
        let sm = convert(&bm).unwrap();
        let reparsed = crate::parsers::etterna::parse_sm(&sm).unwrap();
        assert_eq!(reparsed.notes.len(), bm.notes.len(),
            "roundtrip note count: {} vs {}", reparsed.notes.len(), bm.notes.len());
        assert!((reparsed.timing_points[0].bpm() - 154.4).abs() < 1.0,
            "roundtrip bpm: {}", reparsed.timing_points[0].bpm());
    }

    #[test]
    fn test_decoded_rows_do_not_collapse() {
        // Simulates the inoqx-decode scenario: first TP at 8706ms, BPM 220,
        // notes at 1/2 beat intervals. Snap should be 48 (finest), and
        // notes at different beat fractions must land on different rows.
        let osu = r#"osu file format v14

[General]
AudioFilename: audio.mp3
Mode: 3

[Metadata]
Title:decode test
Artist:inoqx
Creator:Jhown
Version:test
Source:

[Difficulty]
CircleSize:4

[TimingPoints]
8706,272.727272727273,4,1,0,30,1,0

[HitObjects]
448,192,8706,5,0,0:0:0:0:
192,192,8842,1,0,0:0:0:0:
64,192,8842,1,0,0:0:0:0:
320,192,8978,1,0,0:0:0:0:
192,192,9115,1,0,0:0:0:0:
"#;
        let bm = parse_osu(osu).unwrap();
        let sm = convert(&bm).unwrap();

        // The first note (col 3) should be row 0001, not 1111
        // The second group (col 1 + col 0) should be row 1100
        // Verify no row has notes in ALL four columns (that would mean collision)
        for line in sm.lines() {
            if line == "1111" {
                panic!("found phantom row 1111 — notes are collapsing into same row:\n{}", sm);
            }
        }

        // Verify the expected note rows appear (only counting note-data lines)
        let note_rows: Vec<&str> = sm.lines()
            .filter(|l| l.chars().all(|c| c == '0' || c == '1' || c == '2' || c == '3'))
            .filter(|l| l.contains('1') || l.contains('2') || l.contains('3'))
            .collect();
        assert!(note_rows.contains(&"0001"), "missing 0001 (col 3): {:?}", note_rows);
        assert!(note_rows.contains(&"1100"), "missing 1100 (col 0+1): {:?}", note_rows);
        assert!(note_rows.contains(&"0010"), "missing 0010 (col 2): {:?}", note_rows);
        assert!(note_rows.contains(&"0100"), "missing 0100 (col 1): {:?}", note_rows);
    }

    #[test]
    fn test_converter_with_notes_before_tp() {
        // Simulates the user's laura les - Haunted map:
        // first TP at 752ms, BPM 154.4, notes starting at 169ms
        let osu = r#"osu file format v14

[General]
AudioFilename: audio.mp3
Mode: 3

[Metadata]
Title:Haunted
Artist:laura les
Creator:Mapper
Version:4K Hard
Source:

[Difficulty]
CircleSize:4

[TimingPoints]
752,388.6,4,0,0,100,1,0

[HitObjects]
64,192,169,1,0,0:0:0:0:
192,192,363,1,0,0:0:0:0:
320,192,557,1,0,0:0:0:0:
448,192,751,1,0,0:0:0:0:
64,192,945,1,0,0:0:0:0:
192,192,1139,1,0,0:0:0:0:
320,192,1333,1,0,0:0:0:0:
448,192,1527,1,0,0:0:0:0:
"#;
        let bm = parse_osu(osu).unwrap();
        let sm = convert(&bm).unwrap();
        println!("=== SM OUTPUT (notes before TP) ===\n{}", sm);
        // BPMS check
        assert!(sm.contains("#BPMS:"), "BPMS line missing");
        assert!(sm.contains("0.000="), "first BPM should be at beat 0");
        // OFFSET should be negative (shifted back by 1 measure so beat 0 precedes audio)
        assert!(sm.contains("#OFFSET:-"), "offset should be negative (beat 0 before audio)");
        // Notes count in the measures (at least 8 '1's for 8 tap notes)
        let note_count = sm.matches('1').count();
        assert!(note_count >= 8, "expected at least 8 notes, got {}", note_count);
        // No negative-beat overflow issues — all notes in measures
        assert!(!sm.contains(",,\n"), "no empty measures");
        assert!(!sm.contains(",0000\n"), "no empty measures");
    }
}


