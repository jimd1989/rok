use std::array;
use std::f32::consts::TAU;
use crate::constants::global::BLOCK_LEN;

const WAVETABLE_LEN: usize = 4096;
const OSCS_LEN: usize = 16;

pub struct Oscs {
  pub inc: f32,
  pub pitches: [f32; OSCS_LEN], /* should have parameter smoothing */
  pub phases: [[f32; OSCS_LEN],
  pub samples: [f32; OSCS_LEN], /* should have some kind of BLOCK_SIZE */
  pub sine: [f32; WAVETABLE_LEN],
}

impl Oscs {
  pub fn new(rate: usize) -> Self {
    let inc = 1.0 / rate as f32;
    let sine = array::from_fn(|n| {
      let phase = (n as f32 / WAVETABLE_LEN as f32) * TAU;
      phase.sin()
    });
    let pitches = [0.0; OSCS_LEN];
    let phases = [0.0; OSCS_LEN];
    let samples = [0.0; OSCS_LEN];
    Self { inc, pitches, phases, samples, sine }
  }
  pub fn set_pitch(&mut self, n: usize, hz: f32) {
    self.pitches[n] = hz * self.inc;
  }
  pub fn oscillate(&mut self) {
    let iter = self
      .phases
      .iter_mut()
      .zip(&self.pitches)
      .zip(self.samples.iter_mut());
    for ((phase, &pitch), sample) in iter {
      /* lerp eventually */
      let idx = (*phase * WAVETABLE_LEN as f32) as usize & (WAVETABLE_LEN - 1);
      *sample = self.sine[idx];
      *phase = (*phase + pitch).fract();
    }
  }
}
