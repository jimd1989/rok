#![allow(warnings)]
use std::io::{self, Read};

use crate::audio::audio_buffer::AudioBuffer;
use crate::ffi::poll::Pfds;
use crate::ffi::sndio::{Sio, sio_par};
use crate::ffi::stdin::set_stdin_non_blocking;

mod audio {
  pub mod audio_buffer;
}

mod ffi {
  pub mod poll;
  pub mod sndio;
  pub mod stdin;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  set_stdin_non_blocking()?;
  let mut sio = Sio::open(None)?;
  let mut p = sio_par::new();
  sio.setpar(&mut p)?;
  sio.getpar(&mut p)?;
  let mut audio_buffer = AudioBuffer::new(p);
  sio.start()?;
  let mut pfds = Pfds::new(&mut sio);

  let mut stdin = io::stdin();
  let mut stdin_buf = [0u8; 4096];

  loop {
    let polled = pfds.poll(&mut sio)?;
    if (pfds.is_stdin_ready()) {
      match stdin.read(&mut stdin_buf) {
        Ok(0) => break,
        Ok(n) => {
          println!("stdin ({} bytes): {:?}", n, &stdin_buf[..n]);
          if stdin_buf[..n].contains(&b'q') {
            break;
          }
        }
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
        Err(e) => return Err(e.into()),
      }
    }
    let sndio_ready = pfds.is_sndio_ready(&mut sio)?;
    if sndio_ready {
      let written = sio.write(&audio_buffer.bytes)?;
      println!("{}", written);
    }
  }
  sio.stop()?;
  Ok(())
}
