use std::io::Read;

const LINE_LENGTH: usize = 4096;

pub struct StdinBuffer {
  stdin: std::io::Stdin,
  buffer: Vec<u8>,
}

impl StdinBuffer {
  pub fn new() -> Self {
    Self { stdin: std::io::stdin(), buffer: vec![0u8; LINE_LENGTH] }
  }
  pub fn read(&mut self) -> Result<usize, String> {
    match self.stdin.read(&mut self.buffer) {
      Ok(n) => {
        //println!("stdin ({} bytes): {:?}", n, &self.buffer[..n]);
        Ok(n)
      }
      Err(e) => return Err(e.to_string()),
    }
  }
  pub fn read_f32(&mut self) -> Result<f32, String> {
    /* temporary */
    let n = self.read()?;
    let s = std::str::from_utf8(&self.buffer[..n]).map_err(|e| e.to_string())?;
    s.trim().parse::<f32>().map_err(|e| e.to_string())
  }
}
