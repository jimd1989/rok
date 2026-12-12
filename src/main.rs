#![allow(warnings)]
use std::io::{self, Read};

use crate::audio::audio_buffer::AudioBuffer;
use crate::audio::dsp::Dsp;
use crate::eval::eval::eval_cmds;
use crate::ffi::poll::Pfds;
use crate::ffi::sndio::{Mio, Sio, sio_par};
use crate::ffi::stdin::set_stdin_non_blocking;
use crate::parse::midi_buffer::MidiBuffer;
use crate::parse::midi_parser::MidiParser;
use crate::parse::stdin_buffer::StdinBuffer;

mod audio {
  pub mod audio_buffer;
  pub mod dsp;
  pub mod envelope;
  pub mod mixer;
  pub mod osc;
  pub mod parameter;
  pub mod pitch;
}

mod constants {
  pub mod curve;
  pub mod global;
}

mod eval {
  pub mod eval;
}

mod ffi {
  pub mod poll;
  pub mod sndio;
  pub mod stdin;
}

mod parse {
  pub mod cmd;
  pub mod midi_buffer;
  pub mod midi_parser;
  pub mod stdin_buffer;
  pub mod stdin_parser;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  set_stdin_non_blocking()?;
  let mut stdin_buffer = StdinBuffer::new();
  let mut sio = Sio::open(None)?;
  let mut mio = Mio::open(None)?;
  let mut p = sio_par::new();
  sio.setpar(&mut p)?;
  sio.getpar(&mut p)?;
  let mut audio_buffer = AudioBuffer::new(p);
  let mut midi_buffer = MidiBuffer::new();
  let mut midi_parser = MidiParser::new(4);
  sio.start()?;
  let mut pfds = Pfds::new(&mut sio, mio.as_mut());
  let mut dsp = Dsp::new(p.rate, p.pchan);
  dsp.pitches.set_pitch(0, 440.0);
  loop {
    let polled = pfds.poll(&mut sio, mio.as_mut())?;
    if (pfds.is_stdin_ready()) {
      /* parse cmds here too */
      let v = stdin_buffer.read_f32()?.clamp(0.0, 1.0);
      dsp.mixer.set_master(v);
    }
    match mio {
      Some(ref mut ω) => {
        if pfds.is_midi_in_ready(ω)? {
          let cmds = midi_parser.parse(midi_buffer.read(ω)?)?;
          eval_cmds(&mut dsp, &cmds);
        }
      }
      None => ()
    }
    let sndio_ready = pfds.is_sndio_ready(&mut sio)?;
    if sndio_ready {
      audio_buffer.render(&mut dsp);
      audio_buffer.mixdown();
      let written = sio.write(&audio_buffer.bytes)?;
    }
  }
  sio.stop()?;
  Ok(())
}
