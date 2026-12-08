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
  pub fn read(&mut self, mio: &mut Mio) -> Result<(), String> {
    loop {
      let bytes_read = mio.read(&mut self.bytes)?;
      if bytes_read == 0 {
        return Ok(())
      }
      //println!("read {} MIDI bytes", bytes_read);
    }
  }
}
