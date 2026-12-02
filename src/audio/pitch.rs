use crate::constants::global::{BLOCK_LEN, OSCS_LEN};

pub struct Pitches {
  inc_min: f32,
  incs: [[f32; BLOCK_LEN]; OSCS_LEN],
  /* some kind of phase tracking for envelopes over pitch? */
}

impl Pitches {
  pub fn new(rate: u32) -> Self {
    let inc_min = 1.0 / rate as f32;
    let incs = [[0.0; BLOCK_LEN]; OSCS_LEN];
    Self { inc_min, incs }
  }
  pub fn set_pitch(&mut self, n: usize, hz: f32) {
    self.incs[n].fill(self.inc_min * hz); /* eventually dynamic */
  }
  pub fn get_pitches(&mut self, n: usize) -> &[[f32; BLOCK_LEN]] {
    &self.incs[..n]
  }
}
