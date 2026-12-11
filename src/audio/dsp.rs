/* master object that generates on BLOCK_LEN * PCHAN of interleaved floats */
use crate::audio::envelope::Envs;
use crate::audio::mixer::Mixer;
use crate::audio::osc::Oscs;
use crate::audio::pitch::Pitches;
use crate::constants::global::BLOCK_LEN;

const INSTRUMENT_COUNT: usize = 1;

pub struct Dsp {
  pub envs: Envs,
  pub mixer: Mixer,
  pub oscs: Oscs,
  pub pitches: Pitches,
  /* eventually render envelopes, mixers, etc in here too */
}

impl Dsp {
  pub fn new(rate: u32, pchan: u32) -> Self {
    let mut envs = Envs::new(rate);
    envs.set_sustain(0, 1.0);
    let mixer = Mixer::new(rate, pchan, INSTRUMENT_COUNT);
    let oscs = Oscs::new();
    let pitches = Pitches::new(rate);
    Self { envs, mixer, oscs, pitches }
  }
  pub fn render(&mut self) -> &[f32] {
    let env_values = self.envs.render();
    let mut sines = self.oscs.oscillate(self.pitches.get_pitches(INSTRUMENT_COUNT));
    for (ev, s) in env_values.iter().zip(sines.iter_mut()) {
      /* need to temp mix */
    }
    return self.mixer.mix(sines);
  }
}
