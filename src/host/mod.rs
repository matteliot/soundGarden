//! Host-only demo: `cargo sim [OUT.wav]` plays `score` on the modelled
//! guitar through the patch (see `pedalkit::host`). `SG_NO_FEEDBACK=1` skips
//! the feedback hold.

mod score;

use crate::entry::ENTRY;
use crate::pedalkit::host::stats::{rms, to_db};
use crate::pedalkit::host::{self, Options, SRU};

pub fn main() {
    let out = host::out_path("target/render/soundgarden_demo.wav");
    let (events, total) = score::score();
    let o = Options { first: "heavy (drop-D riff in 7/8)", input_trim: 0.6, working: 16 };
    let r = host::render(&ENTRY, events, total, o);
    if let Some((l, _)) = r.section("heavy + feedback") {
        // Bloom: compare the first and last second of the sustained note.
        let s = SRU;
        let early = rms(&l[s / 2..s / 2 + s]);
        let late = rms(&l[l.len() - 2 * s..l.len() - s]);
        println!("feedback bloom: {:.1} dB (1 s in) -> {:.1} dB (4 s in)", to_db(early), to_db(late));
    }
    host::finish(&ENTRY, r, &out);
}
