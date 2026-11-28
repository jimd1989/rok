use std::ffi::{c_int, c_void};
use std::io::{self, Read};

pub fn set_stdin_non_blocking() -> Result<(), String> {
  unsafe {
    let flags = libc::fcntl(libc::STDIN_FILENO, libc::F_GETFL);
    if flags < 0 {
      return Err("Failed to set stdin non-blocking".to_string());
    }
    let nb = flags | libc::O_NONBLOCK;
    let res = libc::fcntl(libc::STDIN_FILENO, libc::F_SETFL, nb);
    if flags < 0 {
      return Err("Failed to set stdin non-blocking".to_string());
    }
    Ok(())
  }
}
