/* master object that generates on BLOCK_LEN * PCHAN of interleaved floats */
use crate::audio::osc::Oscs;
use crate::audio::pitch::Pitches;
use crate::constants::global::BLOCK_LEN;

pub struct Dsp {
  pub oscs: Oscs,
  pub pitches: Pitches,
  /* eventually render envelopes, mixers, etc in here too */
}

impl Dsp {
  pub fn new(rate: u32) -> Self {
    let oscs = Oscs::new();
    let pitches = Pitches::new(rate);
    Self { oscs, pitches }
  }
  pub fn render(&mut self) -> &[f32; BLOCK_LEN] {
    &self.oscs.oscillate(self.pitches.get_pitches(1))[0]
  }
}
