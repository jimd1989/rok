use crate::ffi::sndio::sio_par;

pub struct AudioBuffer {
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
        Self { par, mix, bytes }
    }
}
