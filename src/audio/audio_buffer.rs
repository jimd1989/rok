use crate::audio::dsp::Dsp;
use crate::constants::global::BLOCK_LEN;
use crate::ffi::sndio::sio_par;

pub struct AudioBuffer {
  pub blocks: usize,
  pub par: sio_par,
  pub mix: Vec<f32>,
  pub bytes: Vec<u8>,
}

impl AudioBuffer {
  pub fn new(par: sio_par) -> Self {
    let frames = par.round as usize;
    let channels = par.pchan as usize;
    let bps = par.bps as usize;
    let mix_len = frames * channels;
    let bytes_len = frames * channels * bps;
    let mix = vec![0.0; mix_len];
    let bytes = vec![0u8; bytes_len];
    let blocks = frames / BLOCK_LEN;
    Self { blocks, par, mix, bytes }
  }
  pub fn render(&mut self, dsp: &mut Dsp) {
    /* assumes channels are already interleaved */
    let ch = self.par.pchan as usize;
    for mix_block in self.mix.chunks_exact_mut(BLOCK_LEN * ch) {
      mix_block.copy_from_slice(dsp.render());
    }
  }
  pub fn mixdown(&mut self) {
    for (f, bytes) in self.mix.iter().zip(self.bytes.chunks_exact_mut(2)) {
      /* dither eventually */
      let s16 = (f.clamp(-1.0, 1.0) * (i16::MAX as f32)) as i16;
      let bs = s16.to_le_bytes();
      bytes.copy_from_slice(&bs);
    }
  }
}
