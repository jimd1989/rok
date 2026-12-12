use std::ops::Sub;
use crate::audio::parameter::Parameters;
use crate::constants::curve::{EXP_DECAY, WAVETABLE_MOD};
use crate::constants::global::BLOCK_LEN;

const ε: f32 = 1e-6;
const STAGE_END_THRESHOLD: f32 = 1.0 - ε;
const ENVS_LEN: usize = 16;
const ENV_PARAMETERS: usize = 5;
const SMOOTH_TIME: f32 = 2.0;

#[derive(Clone, Copy, PartialEq)]
enum STAGE {
  Attack = 0,
  Decay = 1,
  Sustain = 2,
  Release = 3,
  Hold = 4,
  Zeroing = 5,
  Inactive = 6,
}

impl Sub for STAGE {
  type Output = usize;
  fn sub(self, rhs: Self) -> Self::Output {
    (self as usize) - (rhs as usize)
  }
}

pub struct Envs {
  time_unit: f32,
  phases: [f32; ENVS_LEN],
  pub stages: [STAGE; ENVS_LEN],
  start_levels: [f32; ENVS_LEN],
  parameters: Parameters,
  values: [[f32; BLOCK_LEN]; ENVS_LEN],
}

impl Envs {
  pub fn new(rate: u32) -> Self {
    let time_unit = 1.0 / (rate as f32);
    let phases = [0.0; ENVS_LEN];
    let stages = [STAGE::Inactive; ENVS_LEN];
    let start_levels = [0.0; ENVS_LEN];
    let n = ENVS_LEN * ENV_PARAMETERS;
    let parameters = Parameters::new(rate, n, SMOOTH_TIME);
    let values = [[0.0; BLOCK_LEN]; ENVS_LEN];
    let mut envs = Self { 
      time_unit, phases, stages, start_levels, parameters, values 
    };
    for m in 0 .. ENVS_LEN {
      envs.set_attack(m, 0.0);
      envs.set_decay(m, 0.0);
      envs.set_sustain(m, 1.0);
      envs.set_release(m, 0.0);
      envs.set_hold(m, 0.0);
    }
    envs
  }
  fn attack(mut θ: f32, parameter: &[f32; BLOCK_LEN], 
    start: f32, output: &mut [f32; BLOCK_LEN]) -> f32 {
    let span = 1.0 - start;
    for (p, out) in parameter.iter().zip(output.iter_mut()) {
      let n = (θ.min(1.0) * (WAVETABLE_MOD as f32)) as usize;
      *out = start + span * (1.0 - EXP_DECAY[n]);
      θ += p;
    }
    θ
  }
  fn decay(mut θ: f32, parameter: &[f32; BLOCK_LEN], 
    sustain: &[f32; BLOCK_LEN], output: &mut [f32; BLOCK_LEN]) -> f32 {
    for ((p, out), s) in parameter.iter()
      .zip(output.iter_mut())
      .zip(sustain.iter()) {
      let n = (θ.min(1.0) * (WAVETABLE_MOD as f32)) as usize;
      /* lerp eventually */
      *out = s + (1.0 - s) * EXP_DECAY[n];
      θ += p;
    }
    θ
  }
  fn sustain(parameter: &[f32; BLOCK_LEN], output: &mut [f32; BLOCK_LEN]) {
    output.copy_from_slice(parameter);
  }
  fn release(mut θ: f32, parameter: &[f32; BLOCK_LEN],
    start: f32, output: &mut [f32; BLOCK_LEN]) -> f32 {
    for (p, out) in parameter.iter().zip(output.iter_mut()) {
      let n = (θ.min(1.0) * (WAVETABLE_MOD as f32)) as usize;
      *out = start * EXP_DECAY[n];
      θ += p;
    }
    θ
  }
  fn hold(mut θ: f32, parameter: &[f32; BLOCK_LEN], 
    sustain: &[f32; BLOCK_LEN], output: &mut [f32; BLOCK_LEN]) -> f32 {
    for ((p, out), s) in parameter.iter()
      .zip(output.iter_mut())
      .zip(sustain.iter()) {
          *out = *s;
          θ += p;
        }
    θ
  }
  fn set(&mut self, n: usize, stage: STAGE, seconds: f32) {
    let param_idx = n * ENV_PARAMETERS + stage as usize;
    let inc = self.time_unit / seconds.max(self.time_unit);
    self.parameters.set(param_idx, inc);
  }
  pub fn set_attack(&mut self, n: usize, seconds: f32) {
    self.set(n, STAGE::Attack, seconds);
  }
  pub fn set_decay(&mut self, n: usize, seconds: f32) {
    self.set(n, STAGE::Decay, seconds);
  }
  pub fn set_sustain(&mut self, n: usize, sustain: f32) {
    let param_idx = n * ENV_PARAMETERS + STAGE::Sustain as usize;
    self.parameters.set(param_idx, sustain);
  }
  pub fn set_release(&mut self, n: usize, seconds: f32) {
    self.set(n, STAGE::Release, seconds);
  }
  pub fn set_hold(&mut self, n: usize, seconds: f32) {
    let param_idx = n * ENV_PARAMETERS + STAGE::Hold as usize;
    let inc = if seconds <= 0.0 {
      0.0
    } else {
      self.time_unit / seconds.max(self.time_unit)
    };
    self.parameters.set(param_idx, inc); /* set directly */
  }
  pub fn on(&mut self, n: usize) {
    let stage = self.stages[n];
    let current = match stage {
      STAGE::Inactive | STAGE::Zeroing => 0.0, 
      _ => {
        let [.., last] = self.values[n];
        last
      }
    };
    self.start_levels[n] = current;
    self.phases[n] = 0.0;
    let attack_idx = n * ENV_PARAMETERS + STAGE::Attack as usize;
    let decay_idx = n * ENV_PARAMETERS + STAGE::Decay as usize;
    let hold_idx = n * ENV_PARAMETERS + STAGE::Hold as usize;
    let attack = self.parameters.get(attack_idx);
    let decay = self.parameters.get(decay_idx);
    let hold = self.parameters.get(hold_idx);
    let instant_attack = attack[0] >= STAGE_END_THRESHOLD;
    let instant_decay = decay[0] >= STAGE_END_THRESHOLD;
    let should_hold = hold[0] > ε;
    if instant_attack && instant_decay {
      if should_hold {
        self.stages[n] = STAGE::Hold;
      } else {
        self.stages[n] = STAGE::Sustain;
      }
    } else if instant_attack {
      self.stages[n] = STAGE::Decay;
    } else {
      self.stages[n] = STAGE::Attack;
    }
  }
  pub fn off(&mut self, n: usize) {
    let stage = self.stages[n];
    match stage {
      STAGE::Attack | STAGE::Decay | STAGE::Hold | STAGE::Sustain => {
        let [.., current] = self.values[n];
        self.start_levels[n] = current;
        self.phases[n] = 0.0;
        self.stages[n] = STAGE::Release;
      }
      STAGE::Release | STAGE::Zeroing | STAGE::Inactive => {}
    }
  }
  pub fn render(&mut self) -> &[[f32; BLOCK_LEN]; ENVS_LEN] {
    let parameters = self.parameters.render();
    for (n, θ) in self.phases.iter_mut().enumerate() {
      let stage = self.stages[n];
      match stage {
        /* Have to handle all "do nothing" stages before accessing dynamic
         * parameters like A/D/S/R */
        STAGE::Inactive => continue,
        STAGE::Zeroing => {
          self.values[n].fill(0.0);
          self.stages[n] = STAGE::Inactive;
          continue;
        }
        _ => {}
      }
      let param_idx = n * ENV_PARAMETERS + stage as usize;
      let parameter = &parameters[param_idx];
      let output = &mut self.values[n];
      match stage {
        STAGE::Attack => {
          let start = self.start_levels[n];
          *θ = Self::attack(*θ, parameter, start, output);
          if *θ >= STAGE_END_THRESHOLD {
            let decay_offset = STAGE::Decay - STAGE::Attack;
            let decay = &parameters[param_idx + decay_offset];
            let hold_offset = STAGE::Hold - STAGE::Attack;
            let hold = &parameters[param_idx + hold_offset];
            if decay[0] >= STAGE_END_THRESHOLD {
              if hold[0] > ε {
                self.stages[n] = STAGE::Hold;
              } else {
                self.stages[n] = STAGE::Sustain;
              }
            } else {
              self.stages[n] = STAGE::Decay;
            }
            *θ = 0.0;
          }
        }
        STAGE::Decay => {
          let sustain_offset = STAGE::Sustain - STAGE::Decay;
          let sustain = &parameters[param_idx + sustain_offset];
          let hold_offset = STAGE::Hold - STAGE::Decay;
          let hold = &parameters[param_idx + hold_offset];
          *θ = Self::decay(*θ, parameter, sustain, output);
          if *θ >= STAGE_END_THRESHOLD {
            if hold[0] > ε {
              self.stages[n] = STAGE::Hold;
            } else {
              self.stages[n] = STAGE::Sustain;
            }
            *θ = 0.0;
          }
        }
        STAGE::Hold => {
          let sustain_offset = STAGE::Hold - STAGE::Sustain;
          let sustain = &parameters[param_idx - sustain_offset];
          *θ = Self::hold(*θ, parameter, sustain, output);
          if *θ >= STAGE_END_THRESHOLD {
            let [.., current] = *output;
            self.start_levels[n] = current;
            self.stages[n] = STAGE::Release;
            *θ = 0.0;
          }
        }
        STAGE::Sustain => {
          Self::sustain(parameter, output);
        }
        STAGE::Release => {
          let release_level = self.start_levels[n];
          *θ = Self::release(*θ, parameter, release_level, output);
          if *θ >= STAGE_END_THRESHOLD {
            self.stages[n] = STAGE::Zeroing;
            *θ = 0.0;
          }
        }
        STAGE::Zeroing | STAGE::Inactive => {
          continue;
        }
      }
    }
    &(self.values)
  }
}
