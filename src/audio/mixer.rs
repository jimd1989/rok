/* Take N monophonic internal signals and mix to PCHAN interleaved */
use crate::audio::parameter::Parameters;
use crate::constants::global::BLOCK_LEN;

const SMOOTH_TIME: f32 = 0.75;

pub struct Mixer {
  pchan: usize,
  master: Parameters,
  vols: Vec<Parameters>,
  output: Vec<f32>,
}

impl Mixer {
  pub fn new(rate: u32, pchan: u32, inputs: usize) -> Self {
    let pchan = pchan as usize;
    let master = Parameters::new(rate, 1, SMOOTH_TIME);
    let vols = vec![Parameters::new(rate, pchan, SMOOTH_TIME); inputs];
    let output = vec![0.0; pchan * BLOCK_LEN];
    let mut ω = Self { pchan, master, vols, output };
    let balances = vec![1.0; pchan];
    ω.set_master(1.0);
    for ch in (0 .. pchan) {
      ω.set_channel_balance(ch, &balances);
    }
    ω
  }
  pub fn set_master(&mut self, v: f32) {
    self.master.set(0, v);
  }
  pub fn set_channel_balance(&mut self, ch: usize, vs: &[f32]) {
    let mut vol = &mut self.vols[ch];
    for (n, v) in (0 .. self.pchan).zip(vs.iter()) {
      vol.set(n, *v);
    }
  }
  pub fn mix(&mut self, multi_input_signal: &[[f32; BLOCK_LEN]]) -> &[f32] {
    self.output.fill(0.0);
    let pchan = self.pchan;
    let master_vol = &self.master.render()[0];
    for (vol, sig) in self.vols.iter_mut().zip(multi_input_signal.iter()) {
      let channel_vols = vol.render();
      for (n, &sample) in sig.iter().enumerate() {
        let out_frame = &mut self.output[n * pchan..(n + 1) * pchan];
        for (ch, out_sample) in out_frame.iter_mut().enumerate() {
          *out_sample += sample * channel_vols[ch][n];
        }
      }
    }
    for (n, &master_sample) in master_vol.iter().enumerate() {
      let out_frame: &mut [f32] = &mut self.output[n * pchan..(n + 1) * pchan];
      for out_sample in out_frame.iter_mut() {
        *out_sample *= master_sample;
      }
    }
    &self.output
  }
}
