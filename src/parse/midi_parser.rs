use crate::parse::cmd::Cmd;
use crate::parse::cmd::Cmd::*;

pub struct MidiParser {
  ch: u8,
}

const CHAN_MASK: u8 = 15;
const CMD_MASK: u8 = 240;
const NOTE_OFF: u8 = 128;
const NOTE_ON: u8 = 144;
const SINGLE_BYTE_THRESHOLD: u8 = 244;
const MIDI_CLOCK: u8 = 248;

impl MidiParser {
  pub fn new(user_ch: u8) -> Self {
    let ch = user_ch.clamp(1, 16) - 1;
    Self { ch }
  }
  fn head(buf: &[u8]) -> Result<(u8, &[u8]), String> {
    let head = buf.first().ok_or("unexpected MIDI EOF".to_string())?;
    Ok((*head, &buf[1 ..]))
  }
  fn parse_cmd(listen_ch: u8, buf: &[u8]) 
    -> Result<(&[u8], Option<Cmd>), String> {
    let (head, tail) = Self::head(buf)?;
    if head >= SINGLE_BYTE_THRESHOLD {
      /* ignore single byte messages for now */
      return Ok((tail, None));
    }
    let ch = head & CHAN_MASK;
    let b0 = head & CMD_MASK;
    let [b1, b2, ttail @ ..] = tail else {
      return Err("unexpected MIDI EOF".to_string())
    };
    if ch != listen_ch {
      return Ok((ttail, None));
    }
    let cmd = match b0 {
      NOTE_OFF => Some(NoteOff { note: *b1, vel: *b2 }),
      NOTE_ON if *b2 == 0 => Some(NoteOff { note: *b1, vel: *b2 }),
      NOTE_ON => Some(NoteOn { note: *b1, vel: *b2 }),
      _ => None,
    };
    Ok((ttail, cmd))
  }
  pub fn parse(&self, mut buf: &[u8]) -> Result<Vec<Cmd>, String> {
    let mut cmds = Vec::new();
    while !buf.is_empty() {
      let (tail, cmd) = Self::parse_cmd(self.ch, buf)?;
      if let Some(ω) = cmd {
        cmds.push(ω);
      }
      buf = tail;
    }
    Ok(cmds)
  }
}
