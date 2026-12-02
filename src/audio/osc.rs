use std::array;
use std::f32::consts::TAU;
use std::sync::LazyLock;
use crate::constants::global::{BLOCK_LEN, OSCS_LEN};

const WAVETABLE_LEN: usize = 4096;
const WAVETABLE_MOD: usize = WAVETABLE_LEN - 1;

static SINE: LazyLock<[f32; WAVETABLE_LEN]> = LazyLock::new(|| {
  array::from_fn(|n| {
    let phase = (n as f32 / WAVETABLE_LEN as f32) * TAU;
    phase.sin()
  })
});

/* just track phase and inject pitch/mod indices → increment not determined here
 * can be a slice to avoid redundant work
 * return a similarly sized slice block of samples */

pub struct Oscs {
  phases: [f32; OSCS_LEN],
  samples: [[f32; BLOCK_LEN]; OSCS_LEN],
}

impl Oscs {
  pub fn new() -> Self {
    let phases = [0.0; OSCS_LEN];
    let samples = [[0.0; BLOCK_LEN]; OSCS_LEN];
    Self { phases, samples }
  }
  pub fn oscillate(&mut self, pitches: &[[f32; BLOCK_LEN]]) 
    -> &[[f32; BLOCK_LEN]] {
    let osc_len = pitches.len().min(OSCS_LEN);
    let iter = self.phases[..osc_len]
      .iter_mut()
      .zip(&mut self.samples[..osc_len])
      .zip(&pitches[..osc_len]);
    for ((phase, sample_block), pitch_block) in iter {
      for (sample, &pitch) in sample_block.iter_mut().zip(pitch_block) {
        let idx = (*phase * WAVETABLE_LEN as f32) as usize & WAVETABLE_MOD;
        *sample = SINE[idx];
        *phase = (*phase + pitch).fract();
      }
    }
    &self.samples[..osc_len]
  }
}
