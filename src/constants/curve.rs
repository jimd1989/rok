use std::array;
use std::f32::consts::TAU;
use std::sync::LazyLock;

pub const WAVETABLE_LEN: usize = 4096;
pub const WAVETABLE_MOD: usize = WAVETABLE_LEN - 1;

pub static SINE: LazyLock<[f32; WAVETABLE_LEN]> = LazyLock::new(|| {
  array::from_fn(|n| {
    let phase = (n as f32 / WAVETABLE_LEN as f32) * TAU;
    phase.sin()
  })
});

/* If you want that classic punchy analog attack, simply use 1.0 - EXP_DECAY[n] 
 * rather than a separate table */
const EXP_CURVE_STEEPNESS: f32 = 6.0;

pub static EXP_DECAY: LazyLock<[f32; WAVETABLE_LEN]> = LazyLock::new(|| {
  let min = (-EXP_CURVE_STEEPNESS).exp();
  let denom = 1.0 - min;
  array::from_fn(|n| {
    let t = n as f32 / (WAVETABLE_LEN - 1) as f32;
    ((-EXP_CURVE_STEEPNESS * t).exp() - min) / denom
  })
});
