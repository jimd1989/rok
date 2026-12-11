use crate::ffi::sndio::Mio;

const MIDI_BUF_LEN: usize = 1024; /* 1024 OpenBSD kernel constant? */

pub struct MidiBuffer {
  bytes: [u8; MIDI_BUF_LEN], 
}

impl MidiBuffer {
  pub fn new() -> Self {
    let bytes = [0u8; MIDI_BUF_LEN];
    Self { bytes }
  }
  pub fn read(&mut self, mio: &mut Mio, v: f32) -> Result<f32, String> {
    loop {
      let bytes_read = mio.read(&mut self.bytes)?;
      if bytes_read == 0 {
        return Ok((v))
      }
      if bytes_read == 3 && self.bytes[2] != 0 {
        return Ok((self.bytes[1] as f32 - 48.0) / 36.0)
      }
      if bytes_read == 4 && self.bytes[3] != 0 {
        return Ok((self.bytes[2] as f32 - 48.0) / 36.0)
      }
      println!("{:?}", &self.bytes[..bytes_read]);
      return Ok(v);
    }
  }
}
