//! The `cargo sim` demo: its score (the rendering itself is `pedalkit::host`).
//!
//! Plays a drop-D riff in 7/8 on a modelled electric guitar (see `guitar`:
//! exact tuning, pick and pickup, palm mutes, strums, human timing), drives
//! the patch's entry points the way the firmware does (128-sample blocks,
//! footswitch presses/holds at set times) and writes a stereo float WAV.
//! Prints per-section level stats and fails on NaN or clipping.

use crate::pedalkit::guitar::Note;
use crate::pedalkit::host::{Ev, Score};

// Drop D, a few dissonant neighbours.
const D2: f32 = 73.42;
const A2: f32 = 110.0;
const C3: f32 = 130.81;
const CS3: f32 = 138.59;
const D3: f32 = 146.83;
const EB3: f32 = 155.56;
const F3: f32 = 174.61;
const GS3: f32 = 207.65;
const A3: f32 = 220.0;
const D4: f32 = 293.66;
const F4: f32 = 349.23;

enum Local {
    /// Play these notes, strummed this many seconds apart; `ring` lets what's already sounding carry on.
    Play(Vec<Note>, f32, bool),
    Press,
    Hold,
}

fn local_score() -> (Vec<(f64, Local, &'static str)>, f64) {
    let mut ev = vec![];
    let eighth = 0.2;
    // Small, repeatable timing slop: nobody plays exactly on the grid.
    let mut seed: u32 = 0x1357_9bdf;
    let mut slop = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed as f64 / u32::MAX as f64 * 2.0 - 1.0) * 0.006
    };
    // Heavy: 4 bars of 7/8 over an open low-D drone, flat-2 and tritone rubs. Single low Ds are palm-muted chugs; the chords ring.
    let bar: [&'static [f32]; 7] = [&[D2, A2, D3], &[D2], &[D2], &[D2, EB3], &[D2], &[D2, GS3], &[C3, F3]];
    let mut t = 0.1;
    for _ in 0..4 {
        for (k, c) in bar.into_iter().enumerate() {
            let notes: Vec<Note> = if c.len() == 1 { vec![Note::new(c[0]).pm()] } else { c.iter().map(|f| Note::new(*f).vel(if k == 0 { 0.95 } else { 0.85 })).collect() };
            ev.push((t + slop(), Local::Play(notes, 0.009, false), ""));
            t += eighth;
        }
    }
    // Black Hole slow, then fast: ringing arpeggios sliding down chromatically.
    for label in ["black hole (slow rotary)", "black hole fast"] {
        ev.push((t, Local::Press, label));
        t += 0.1;
        for root in [D3, CS3, C3] {
            for (k, f) in [root, A3, D4, F4].into_iter().enumerate() {
                ev.push((t + slop(), Local::Play(vec![Note::new(f).vel(0.7)], 0.0, k != 0), ""));
                t += 0.33;
            }
        }
        t += 0.3;
    }
    ev.push((t, Local::Press, "heavy + feedback (sustained D)"));
    if std::env::var_os("SG_NO_FEEDBACK").is_none() {
        ev.push((t + 0.01, Local::Hold, ""));
    }
    // Held in front of a loud amp, the strings keep ringing (the amp drives them), so this chord sustains far longer than a plucked one would.
    ev.push((t + 0.1, Local::Play([D2, A2, D3].iter().map(|f| Note::new(*f).vel(0.95).t60(30.0)).collect(), 0.012, false), ""));
    t += 6.0;
    (ev, t)
}

/// The score as pedalkit events.
pub fn score() -> (Score, f64) {
    let (ev, total) = local_score();
    (ev.into_iter().map(|(t, e, l)| (t as f64, e.into(), l)).collect(), total as f64)
}

impl From<Local> for Ev {
    fn from(e: Local) -> Ev {
        match e {
            Local::Play(notes, strum, ring) => Ev::Play(notes, strum, ring),
            Local::Press => Ev::Press,
            Local::Hold => Ev::Hold,
        }
    }
}
