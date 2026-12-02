#![allow(warnings)]
use std::io::{self, Read};

use crate::audio::audio_buffer::AudioBuffer;
use crate::audio::osc::Oscs;
use crate::ffi::poll::Pfds;
use crate::ffi::sndio::{Sio, sio_par};
use crate::ffi::stdin::set_stdin_non_blocking;
use crate::parse::stdin_buffer::StdinBuffer;

mod audio {
  pub mod audio_buffer;
  pub mod osc;
}

mod constants {
  pub mod global;
}

mod ffi {
  pub mod poll;
  pub mod sndio;
  pub mod stdin;
}

mod parse {
  pub mod stdin_buffer;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  set_stdin_non_blocking()?;
  let mut stdin_buffer = StdinBuffer::new();
  let mut sio = Sio::open(None)?;
  let mut p = sio_par::new();
  sio.setpar(&mut p)?;
  sio.getpar(&mut p)?;
  let mut audio_buffer = AudioBuffer::new(p);
  sio.start()?;
  let mut pfds = Pfds::new(&mut sio);
  loop {
    let polled = pfds.poll(&mut sio)?;
    if (pfds.is_stdin_ready()) {
      stdin_buffer.read();
    }
    let sndio_ready = pfds.is_sndio_ready(&mut sio)?;
    if sndio_ready {
      audio_buffer.mixdown();
      let written = sio.write(&audio_buffer.bytes)?;
      println!("{}", written);
    }
  }
  sio.stop()?;
  Ok(())
}
