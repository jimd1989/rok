use crate::audio::parameter::Parameters;
use crate::constants::curve::{EXP_DECAY, WAVETABLE_MOD};
use crate::constants::global::BLOCK_LEN;

const ε: f32 = 1e-6;
const ENVS_LEN: usize = 16;
const ENV_PARAMETERS: usize = 4;
const SMOOTH_TIME: f32 = 2.0;

#[derive(Clone, Copy, PartialEq)]
enum STAGE {
  Attack = 0,
  Decay = 1,
  Sustain = 2,
  Release = 3,
  Inactive = 4,
}

pub struct Envs {
  phases: [f32; ENVS_LEN],
  stages: [STAGE; ENVS_LEN],
  parameters: Parameters,
  values: [[f32; BLOCK_LEN]; ENVS_LEN],
}

impl Envs {
  pub fn new(rate: u32) -> Self {
    let phases = [0.0; ENVS_LEN];
    let stages = [STAGE::Inactive; ENVS_LEN];
    let prev_stages = [STAGE::Inactive; ENVS_LEN];
    let n = ENVS_LEN * ENV_PARAMETERS;
    let parameters = Parameters::new(rate, n, SMOOTH_TIME);
    let values = [[0.0; BLOCK_LEN]; ENVS_LEN];
    Self { phases, stages, parameters, values }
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
  pub fn render(&mut self) -> &[[f32; BLOCK_LEN]; ENVS_LEN] {
    let parameters = self.parameters.render();
    for (n, θ) in self.phases.iter_mut().enumerate() {
      let stage = self.stages[n];
      if stage == STAGE::Inactive {
        continue;
      }
      let param_idx = n * ENV_PARAMETERS + stage as usize;
      let parameter = &parameters[param_idx];
      let mut output = &mut self.values[n];
      /* should probably have specific A/D/S/R methods here */
      match stage {
        /* attack is just reverse decay? */
        STAGE::Decay => {
          let sustain = &parameters[param_idx + 1];
          *θ = Self::decay(*θ, parameter, sustain, output);
          if *θ >= (1.0 - ε) {
            self.stages[n] = STAGE::Sustain;
            *θ = 0.0;
          }
        }
        /* sustain needs special behavior */
        /* release should zero output when finished */
        /* still need to match inactive here */
        _ => todo!(),
      }
    }
    &(self.values)
  }
}
