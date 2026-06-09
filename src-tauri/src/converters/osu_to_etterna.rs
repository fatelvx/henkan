use crate::models::beatmap::Beatmap;
use anyhow::Result;

pub fn convert(beatmap: &Beatmap) -> Result<String> {
    let mut output = String::new();

    output.push_str("#TITLE:");
    output.push_str(&escape_sm(&beatmap.title));
    output.push_str(";\n");

    output.push_str("#SUBTITLE:;\n");
    output.push_str("#ARTIST:");
    output.push_str(&escape_sm(&beatmap.artist));
    output.push_str(";\n");

    output.push_str("#TITLETRANSLIT:");
    output.push_str(&escape_sm(&beatmap.difficulty_name));
    output.push_str(";\n");

    output.push_str("#ARTISTTRANSLIT:;\n");
    output.push_str("#CREDIT:");
    output.push_str(&escape_sm(&beatmap.creator));
    output.push_str(";\n");

    output.push_str("#MUSIC:");
    output.push_str(&escape_sm(&beatmap.audio_filename));
    output.push_str(";\n");

    if let Some(ref bg) = beatmap.background_filename {
        output.push_str(&format!("#BACKGROUND:{};\n", escape_sm(bg)));
    }

    output.push_str("#OFFSET:0.000;\n");
    output.push_str(&format!(
        "#SAMPLESTART:{:.3};\n",
        beatmap.preview_time / 1000.0
    ));
    output.push_str("#SAMPLELENGTH:10.000;\n");
    output.push_str("#SELECTABLE:YES;\n");

    let bpms = compute_bpms(beatmap);
    output.push_str("#BPMS:");
    let bpm_strs: Vec<String> = bpms
        .iter()
        .map(|(beat, bpm)| format!("{:.3}={:.3}", beat, bpm))
        .collect();
    output.push_str(&bpm_strs.join(","));
    output.push_str(";\n");

    let stops = compute_stops(beatmap);
    output.push_str("#STOPS:");
    let stop_strs: Vec<String> = stops
        .iter()
        .map(|(beat, sec)| format!("{:.3}={:.3}", beat, sec))
        .collect();
    output.push_str(&stop_strs.join(","));
    output.push_str(";\n");

    output.push_str("#DISPLAYBPM:;\n");

    output.push_str(&generate_notes_section(beatmap, &bpms, &stops));

    Ok(output)
}

fn escape_sm(s: &str) -> String {
    s.replace(';', "\\;")
}

fn compute_bpms(beatmap: &Beatmap) -> Vec<(f64, f64)> {
    let mut bpms = Vec::new();

    for point in &beatmap.timing_points {
        if point.uninherited && point.beat_length > 0.0 {
            let bpm = 60_000.0 / point.beat_length;
            let beat = ms_to_beat(point.time_ms, &beatmap.timing_points);
            bpms.push((beat, bpm));
        }
    }

    if bpms.is_empty() {
        bpms.push((0.0, 120.0));
    }

    bpms
}

fn compute_stops(_beatmap: &Beatmap) -> Vec<(f64, f64)> {
    Vec::new()
}

fn ms_to_beat(time_ms: f64, timing_points: &[crate::models::timing::TimingPoint]) -> f64 {
    if timing_points.is_empty() {
        return time_ms / 500.0;
    }

    let mut beat: f64 = 0.0;
    let mut prev_time: f64 = 0.0;
    let mut prev_bpm: f64 = 60_000.0 / timing_points[0].beat_length;

    for point in timing_points {
        if !point.uninherited || point.beat_length <= 0.0 {
            continue;
        }
        if time_ms <= point.time_ms {
            let dt = time_ms - prev_time;
            beat += dt / prev_bpm;
            return beat;
        }
        let dt = point.time_ms - prev_time;
        beat += dt / prev_bpm;
        prev_time = point.time_ms;
        prev_bpm = 60_000.0 / point.beat_length;
    }

    let dt = time_ms - prev_time;
    beat += dt / prev_bpm;
    beat
}

fn generate_notes_section(
    beatmap: &Beatmap,
    bpms: &[(f64, f64)],
    _stops: &[(f64, f64)],
) -> String {
    let step_type = match beatmap.keys {
        4 => "dance-single",
        5 => "pump-single",
        7 => "kbx-single",
        8 => "dance-double",
        _ => "dance-single",
    };

    let difficulty_name = if beatmap.difficulty_name.is_empty() {
        "Converted"
    } else {
        &beatmap.difficulty_name
    };

    let meter = compute_meter(beatmap);

    let mut output = String::new();
    output.push_str(&format!("#NOTES:\n    {}:\n    {}:\n    {}:\n    0.777,0.444,0.111,0.111,0.222:\n", step_type, difficulty_name, meter));

    let measures = notes_to_measures(beatmap, bpms);
    output.push_str(&measures);
    output.push_str(";\n");

    output
}

fn compute_meter(beatmap: &Beatmap) -> u32 {
    let tap_count = beatmap
        .notes
        .iter()
        .filter(|n| !n.hold)
        .count() as f64;
    let duration = beatmap.duration_ms() / 1000.0;
    if duration > 0.0 {
        let nps = tap_count / duration;
        (nps / 2.0).round().max(1.0) as u32
    } else {
        1
    }
}

fn notes_to_measures(beatmap: &Beatmap, _bpms: &[(f64, f64)]) -> String {
    if beatmap.notes.is_empty() {
        return "0000\n".to_string();
    }

    let keys = beatmap.keys;
    let end_time = beatmap
        .notes
        .iter()
        .map(|n| n.hold_end_ms.unwrap_or(n.time_ms))
        .fold(0.0, f64::max)
        + 1000.0;

    let max_beat = ms_to_beat(end_time, &beatmap.timing_points);
    let num_measures = (max_beat / 4.0).ceil() as usize;

    let mut measures: Vec<Vec<Vec<char>>> = Vec::with_capacity(num_measures);
    for _ in 0..num_measures {
        let mut measure: Vec<Vec<char>> = Vec::new();
        for _ in 0..4 {
            measure.push(vec!['0'; keys as usize]);
        }
        measures.push(measure);
    }

    for note in &beatmap.notes {
        let time = note.time_ms;
        let beat = ms_to_beat(time, &beatmap.timing_points);
        let measure_idx = (beat / 4.0).floor() as usize;
        if measure_idx >= num_measures {
            continue;
        }

        let beat_in_measure = beat - (measure_idx as f64 * 4.0);
        let measure_rows = measure_count(beat_in_measure);

        let row_in_measure = ((beat_in_measure / 4.0) * measure_rows as f64) as usize;
        let row_in_measure = row_in_measure.min(measure_rows - 1);

        if row_in_measure >= measures[measure_idx].len() {
            continue;
        }

        let col = note.column as usize;

        if note.hold {
            measures[measure_idx][row_in_measure][col] = '2';
        } else {
            measures[measure_idx][row_in_measure][col] = '1';
        }
    }

    for note in &beatmap.notes {
        if let Some(end) = note.hold_end_ms {
            let end_beat = ms_to_beat(end, &beatmap.timing_points);
            let end_measure_idx = (end_beat / 4.0).floor() as usize;
            if end_measure_idx >= num_measures {
                continue;
            }
            let end_beat_in_measure = end_beat - (end_measure_idx as f64 * 4.0);
            let end_rows = measure_count(end_beat_in_measure);
            let end_row = ((end_beat_in_measure / 4.0) * end_rows as f64) as usize;
            let end_row = end_row.min(end_rows - 1);

            if end_row < measures[end_measure_idx].len() {
                measures[end_measure_idx][end_row][note.column as usize] = '3';
            }
        }
    }

    let mut output = String::new();
    for (i, measure) in measures.iter().enumerate() {
        for row in measure {
            let line: String = row.iter().collect();
            output.push_str(&line);
            output.push('\n');
        }
        if i < num_measures - 1 {
            output.push_str(",\n");
        }
    }

    output
}

fn measure_count(_beat_in_measure: f64) -> usize {
    4
}
