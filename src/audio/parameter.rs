use crate::constants::global::BLOCK_LEN;

const ε: f32 = 1e-6;

#[derive(Clone)]
pub struct Parameters {
  changing: usize,
  coeff: f32,
  active: Vec<bool>,
  targets: Vec<f32>,
  currents: Vec<f32>,
  values: Vec<[f32; BLOCK_LEN]>,
}

impl Parameters {
  pub fn new(rate: u32, n: usize, smooth_ms: f32) -> Self {
    let changing = 0;
    let τ = (smooth_ms * 0.001).max(ε);
    let coeff = 1.0 - (-1.0 / (τ * rate as f32)).exp();
    let active = vec![false; n];
    let targets = vec![0.0; n];
    let currents = vec![0.0; n];
    let values = vec![[0.0; BLOCK_LEN]; n];
    Self { changing, coeff, active, targets, currents, values }
  }
  pub fn get(&self, n: usize) -> &[f32; BLOCK_LEN] {
    (&self.values[n])
  }
  pub fn set(&mut self, n: usize, value: f32) {
    self.targets[n] = value;
    if !self.active[n] {
      self.active[n] = true;
      self.changing += 1;
    }
  }
  pub fn render(&mut self) -> &Vec<[f32; BLOCK_LEN]> {
    if self.changing == 0 {
      return &self.values;
    }
    let coeff = self.coeff;
    for (((active, current), &target), block) in self.active.iter_mut()
      .zip(self.currents.iter_mut())
        .zip(self.targets.iter())
        .zip(self.values.iter_mut()) {
          if !*active {
            continue;
          }
          let mut state = *current;
          if (target - state).abs() < ε {
            state = target;
            block.fill(target);
            *active = false;
            self.changing -= 1;
          } else {
            for sample in block.iter_mut() {
              state += coeff * (target - state);
              *sample = state;
            }
          }
          *current = state;
        }
    &self.values
  }
}
