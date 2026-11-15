//! soundGarden: a Polyend Endless patch that aims for the most Soundgarden
//! guitar possible.
//!
//! Signal chain (mono in from the left input, stereo out):
//!   tight HPF -> noise gate -> honky pre-mid push -> 2-stage asymmetric fuzz
//!   -> Mids EQ (never scooped) -> 4x12 cab sim -> Leslie rotary -> level
//!   with a controlled-feedback loop around the fuzz for Thayil-style howl.
//!
//! Controls
//!   Left knob   Fuzz   (gain into the fuzz; ~6 to 50 dB)
//!   Mid knob    Mids   (750 Hz peak, -4 to +12 dB; noon = +4 dB, mid-heavy)
//!   Right knob  Level  (output; unity at 3 o'clock)
//!   Footswitch press  cycle mode: Heavy -> Black Hole (slow rotary) -> Black Hole fast -> Heavy
//!   Footswitch hold   feedback on/off (sustained notes bloom into howling feedback)
//!   LED  Heavy: red | Black Hole slow: dim blue | Black Hole fast: magenta
//!        with feedback on: light yellow | light blue | pastel green
//!
//! The sound lives in `sound_garden` (built from `pedalkit` blocks set by its
//! `presets`); the entry points come from `pedalkit::endless_patch!`.
//! Host builds (`cargo sim`) render a demo riff through the same code; see `host`.

#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

/// Reusable blocks (effects, DSP, the Endless ABI); see its docs.
mod pedalkit;

/// The pedal itself.
mod sound_garden;

endless_patch!(kit = crate::pedalkit, pedal = crate::sound_garden::Patch);

#[cfg(not(target_os = "none"))]
mod host;

#[cfg(not(target_os = "none"))]
fn main() {
    host::main();
}
