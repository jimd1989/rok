/* master object that generates on BLOCK_LEN * PCHAN of interleaved floats */
use crate::audio::mixer::Mixer;
use crate::audio::osc::Oscs;
use crate::audio::pitch::Pitches;
use crate::constants::global::BLOCK_LEN;

const INSTRUMENT_COUNT: usize = 1;

pub struct Dsp {
  pub mixer: Mixer,
  pub oscs: Oscs,
  pub pitches: Pitches,
  /* eventually render envelopes, mixers, etc in here too */
}

impl Dsp {
  pub fn new(rate: u32, pchan: u32) -> Self {
    let mixer = Mixer::new(rate, pchan, INSTRUMENT_COUNT);
    let oscs = Oscs::new();
    let pitches = Pitches::new(rate);
    Self { mixer, oscs, pitches }
  }
  pub fn render(&mut self) -> &[f32] {
    let sines = self.oscs.oscillate(self.pitches.get_pitches(INSTRUMENT_COUNT));
    return self.mixer.mix(sines);
  }
}
