#[derive(Debug)]
pub enum Cmd {
  NoteOn { note: u8, vel: u8 },
  NoteOff { note: u8, vel: u8 },
}
