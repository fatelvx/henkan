use crate::models::beatmap::Beatmap;
use crate::models::timing::TimingPoint;
use anyhow::Result;
use std::fmt::Write;

pub fn convert(beatmap: &Beatmap) -> Result<String> {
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

    let offset = compute_offset(beatmap);
    writeln!(out, "#OFFSET:{:.3};", offset)?;
    writeln!(out, "#SAMPLESTART:{:.3};", beatmap.preview_time / 1000.0)?;
    writeln!(out, "#SAMPLELENGTH:10.000;")?;
    writeln!(out, "#SELECTABLE:YES;")?;

    // ── BPMS ─────────────────────────────────────────────────
    let bpms = compute_bpms(beatmap);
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
    writeln!(out, "#DISPLAYBPM:;")?;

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
    writeln!(out, "    {}:", meter)?;
    writeln!(out, "    0,0,0,0,0:")?;

    let measures = notes_to_measures(beatmap, &bpms);
    out.push_str(&measures);
    writeln!(out, ";")?;

    Ok(out)
}

// ── helpers ─────────────────────────────────────────────────

fn escape(s: &str) -> String {
    s.replace(';', "\\;").replace('\n', " ").replace('\r', "")
}

fn compute_offset(beatmap: &Beatmap) -> f64 {
    let first = beatmap.notes.iter().map(|n| n.time_ms).fold(f64::MAX, f64::min);
    if first == f64::MAX { 0.0 } else { first / 1000.0 }
}

fn compute_bpms(beatmap: &Beatmap) -> Vec<(f64, f64)> {
    let mut bpms = Vec::new();
    let tps = &beatmap.timing_points;

    if tps.is_empty() {
        return vec![(0.0, 120.0)];
    }

    for tp in tps {
        if tp.uninherited && tp.beat_length > 0.0 {
            let bpm = 60_000.0 / tp.beat_length;
            let beat = ms_to_beat(tp.time_ms, tps);
            bpms.push((beat, bpm));
        }
    }

    if bpms.is_empty() {
        bpms.push((0.0, 120.0));
    }

    // ensure first BPM is at beat 0
    if !bpms.is_empty() && bpms[0].0 > 0.01 {
        bpms.insert(0, (0.0, bpms[0].1));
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
        return time_ms * bpm / 60_000.0;
    }

    let mut beat = relevant[0].time_ms * 60_000.0 / relevant[0].beat_length;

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

fn compute_meter(beatmap: &Beatmap) -> u32 {
    let taps = beatmap.notes.iter().filter(|n| !n.hold).count() as f64;
    let dur = beatmap.duration_ms / 1000.0;
    if dur > 0.0 {
        (taps / dur / 2.0).round().max(1.0) as u32
    } else {
        1
    }
}

fn notes_to_measures(beatmap: &Beatmap, _bpms: &[(f64, f64)]) -> String {
    if beatmap.notes.is_empty() {
        return "0000\n".to_string();
    }

    let keys = beatmap.keys as usize;
    let tps = &beatmap.timing_points;
    let end = beatmap.notes.iter()
        .map(|n| n.hold_end_ms.unwrap_or(n.time_ms))
        .fold(0.0, f64::max) + 2000.0;

    let max_beat = ms_to_beat(end, tps);
    let num_meas = (max_beat / 4.0).ceil() as usize;
    if num_meas == 0 { return "0000\n".to_string(); }

    // row-count per measure: detect snap from notes
    let mut rows_per_measure = vec![4usize; num_meas];
    for note in &beatmap.notes {
        let b = ms_to_beat(note.time_ms, tps);
        let mi = (b / 4.0).floor() as usize;
        if mi >= num_meas { continue; }
        let bi = b - (mi as f64 * 4.0);
        // find best snap
        for snap in [48, 32, 24, 16, 12, 8, 6, 4] {
            let snapped = (bi * snap as f64 / 4.0).round() / snap as f64 * 4.0;
            if (snapped - bi).abs() < 0.001 {
                if (snap as usize) > rows_per_measure[mi] {
                    rows_per_measure[mi] = snap as usize;
                }
                break;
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

    // place notes
    let mut hold_col = vec![false; keys];
    let mut hold_start = vec![0.0f64; keys];

    for note in &beatmap.notes {
        let b = ms_to_beat(note.time_ms, tps);
        let mi = (b / 4.0).floor() as usize;
        if mi >= num_meas { continue; }
        let bi = b - (mi as f64 * 4.0);
        let nrows = measures[mi].len();
        let ri = ((bi / 4.0) * nrows as f64).round() as usize;
        let ri = ri.min(nrows - 1);
        let col = note.column as usize;

        if note.hold {
            measures[mi][ri][col] = '2';
            hold_col[col] = true;
            hold_start[col] = note.time_ms;
        } else {
            if hold_col[col] {
                // close dangling hold
                let mi2 = mi;
                let ri2 = if ri > 0 { ri - 1 } else { 0 };
                if mi2 < num_meas && ri2 < measures[mi2].len() {
                    measures[mi2][ri2][col] = '3';
                }
                hold_col[col] = false;
            }
            measures[mi][ri][col] = '1';
        }
    }

    // place hold tails
    for note in &beatmap.notes {
        if let Some(end) = note.hold_end_ms {
            let eb = ms_to_beat(end, tps);
            let emi = (eb / 4.0).floor() as usize;
            if emi >= num_meas { continue; }
            let ebi = eb - (emi as f64 * 4.0);
            let nrows = measures[emi].len();
            let eri = ((ebi / 4.0) * nrows as f64).round() as usize;
            let eri = eri.min(nrows - 1);
            if eri < measures[emi].len() && (note.column as usize) < measures[emi][eri].len() {
                measures[emi][eri][note.column as usize] = '3';
            }
            hold_col[note.column as usize] = false;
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


