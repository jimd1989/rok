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
    let sines = self.oscs.oscillate(self.pitches.get_pitches(INSTRUMENT_COUNT));
    let mut tmp_buf = [[0.0; BLOCK_LEN]; 1];
    for ((ev, s), t) in env_values[0].iter()
      .zip(sines[0].iter())
      .zip(tmp_buf[0].iter_mut()) {
        /* note on working, but not off */
        *t = ev * s;
    }
    return self.mixer.mix(&tmp_buf);
  }
}
