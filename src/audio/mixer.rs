/* Take monophonic internal signal and mix to PCHAN interleaved */
use crate::audio::parameter::Parameters;
use crate::constants::global::BLOCK_LEN;

const SMOOTH_TIME: f32 = 5.0;

pub struct Mixer {
  vols: Parameters,
}

impl Mixer {
  pub fn new(rate: u32, pchan: u32) -> Self {
    let master_vol_len = 1;
    let n = master_vol_len + pchan as usize;
    let vols = Parameters::new(rate, n, SMOOTH_TIME);
    Self { vols }
  }
  pub fn mix(&mut self, signal: &[f32; BLOCK_LEN]) {
    let values = self.vols.render();
    let master = &values[0];
    let channels = &values[1..];
    let output = [0.0; BLOCK_LEN * channels.len()];
    /* WIP */
  }
}
