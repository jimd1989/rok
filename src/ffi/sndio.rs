use std::ffi::{CString, c_char, c_int, c_uint, c_void};
use std::mem::MaybeUninit;
use crate::constants::global::BLOCK_LEN;

#[repr(C)]
pub struct sio_hdl {
  _private: [u8; 0],
}

#[repr(C)]
pub struct mio_hdl {
  _private: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct sio_par {
  pub bits: c_uint,
  pub bps: c_uint,
  pub sig: c_uint,
  pub le: c_uint,
  pub msb: c_uint,
  pub rchan: c_uint,
  pub pchan: c_uint,
  pub rate: c_uint,
  pub bufsz: c_uint,
  pub xrun: c_uint,
  pub round: c_uint,
  pub appbufsz: c_uint,
  pub __pad: [c_int; 3],
  pub __magic: c_uint,
}

const BITS: c_uint = 16;
const PCHAN: c_uint = 1;
const RATE: c_uint = 48000;

impl sio_par {
  pub fn new() -> Self {
    /* Eventually parameterize? */
    let mut p = unsafe {
      let mut par = MaybeUninit::<sio_par>::uninit();
      sio_initpar(par.as_mut_ptr());
      par.assume_init()
    };
    p.appbufsz = 240; /* try small; likely overwritten */
    p.bits = BITS;
    p.pchan = PCHAN;
    p.rate = RATE;
    p
  }
}

const SIO_PLAY: c_uint = 1;
const SIO_REC: c_uint = 2;
const MIO_IN: c_uint = 8;
const MIO_OUT: c_uint = 4;

#[link(name = "sndio")]
unsafe extern "C" {
  fn sio_open(name: *const c_char, mode: c_uint, nbio: c_int) -> *mut sio_hdl;
  fn sio_close(hdl: *mut sio_hdl);
  fn sio_initpar(par: *mut sio_par);
  fn sio_setpar(hdl: *mut sio_hdl, par: *mut sio_par) -> c_int;
  fn sio_getpar(hdl: *mut sio_hdl, par: *mut sio_par) -> c_int;
  fn sio_start(hdl: *mut sio_hdl) -> c_int;
  fn sio_stop(hdl: *mut sio_hdl) -> c_int;
  fn sio_write(hdl: *mut sio_hdl, addr: *const c_void, nbytes: usize) 
    -> usize;
  fn sio_nfds(hdl: *mut sio_hdl) -> c_int;
  fn sio_pollfd(hdl: *mut sio_hdl, pfd: *mut libc::pollfd, events: c_int) 
    -> c_int;
  fn sio_revents(hdl: *mut sio_hdl, pfd: *mut libc::pollfd) -> c_int;
  fn sio_eof(hdl: *mut sio_hdl) -> c_int;
  fn mio_open(name: *const c_char, mode: c_uint, nbio: c_int) -> *mut mio_hdl;
  fn mio_close(hdl: *mut mio_hdl);
  fn mio_nfds(hdl: *mut mio_hdl) -> c_int;
  fn mio_pollfd(hdl: *mut mio_hdl, pfd: *mut libc::pollfd, events: c_int)
    -> c_int;
  fn mio_revents(hdl: *mut mio_hdl, pfd: *mut libc::pollfd) -> c_int;
  fn mio_eof(hdl: *mut mio_hdl) -> c_int;
  fn mio_write(hdl: *mut mio_hdl, addr: *const c_void, nbytes: usize) 
    -> usize;
  fn mio_read(hdl: *mut mio_hdl, addr: *mut c_void, nbytes: usize) 
    -> usize;
}

pub struct Sio(pub *mut sio_hdl);

impl Sio {
  pub fn open(dev: Option<&str>)
    -> Result<Self, String>  {
    let name = CString::new(dev.unwrap_or("default"))
      .map_err(|_| "Device name contains null byte".to_string())?;
    let ptr = unsafe { sio_open(name.as_ptr(), SIO_PLAY, 1) };
    if ptr.is_null() { 
      Err("Failed to open sndio".to_string())
    } else { 
      Ok(Sio(ptr))
    }
  }
  pub fn setpar(&mut self, p: &mut sio_par) -> Result<(), String> {
    let code = unsafe { sio_setpar(self.0, p) };
    if (code == 0) {
      Err("Error setting sndio parameters".to_string())
    } else {
      Ok(())
    }
  }
  pub fn getpar(&mut self, p: &mut sio_par) -> Result<(), String> {
    let code = unsafe { sio_getpar(self.0, p) };
    if (code == 0) {
      return Err("Error getting sndio parameters".to_string())
    }
    if (p.bits != BITS) {
      return Err("Error setting bits".to_string())
    }
    if (p.pchan != PCHAN) {
      return Err("Error setting pchan".to_string())
    }
    if (p.rate != RATE) {
      return Err("Error setting rate".to_string())
    }
    if ((p.round as usize % BLOCK_LEN) != 0) {
      /* This is too strict, but it works on my machine™ */
      return Err("Error setting even buffer size".to_string())
    }
    Ok(())
  }
  pub fn start(&mut self) -> Result<(), String> {
    let code = unsafe { sio_start(self.0) };
    if (code == 0) {
      Err("Error starting sndio".to_string())
    } else {
      Ok(())
    }
  }
  pub fn stop(&mut self) -> Result<(), String> {
    let code = unsafe { sio_stop(self.0) };
    if (code == 0) {
      Err("Error stopping sndio".to_string())
    } else {
      Ok(())
    }
  }
  pub fn nfds(&mut self) -> usize {
    (unsafe { sio_nfds(self.0) } as usize)
  }
  pub fn pollfd(&mut self, pfds: &mut [libc::pollfd], events: i16) 
    -> Result<usize, String> {
    let n = unsafe { sio_pollfd(self.0, pfds.as_mut_ptr(), events as i32) };
    if n < 0 {
      Err("sio_pollfd failed".to_string())
    } else {
      Ok(n as usize)
    }
  }
  pub fn revents(&mut self, pfds: &mut [libc::pollfd]) -> Result<i32, String> {
    let rev = unsafe { sio_revents(self.0, pfds.as_mut_ptr()) };
    if rev < 0 {
      Err("sio_revents failed".to_string())
    } else {
      Ok(rev)
    }
  }
  fn eof(&mut self) -> i32 {
    (unsafe { sio_eof(self.0) })
  }
  pub fn write(&mut self, buf: &[u8]) -> Result<usize, String> {
    let mut written = 0;
    while written < buf.len() {
      let remaining = &buf[written..];
      let ptr = remaining.as_ptr() as *const c_void;
      let n = remaining.len();
      let local_written = unsafe { sio_write(self.0, ptr, n) };
      if local_written < 1 {
        if self.eof() != 0 {
          return Err("Audio EOF".to_string());
        }
        break;
      }
      written += local_written;
    }
    Ok(written)
  }
}

impl Drop for Sio {
  fn drop(&mut self) {
    unsafe { sio_close(self.0) };
  }
}

pub struct Mio(pub *mut mio_hdl);

impl Mio {
  pub fn open(dev: Option<&str>)
    -> Result<Option<Self>, String>  {
    let name = CString::new(dev.unwrap_or("default"))
      .map_err(|_| "Device name contains null byte".to_string())?;
    let ptr = unsafe { mio_open(name.as_ptr(), MIO_OUT | MIO_IN, 1) };
    if ptr.is_null() { 
      println!("No MIDI device detected");
      Ok(None)
    } else { 
      Ok(Some(Mio(ptr)))
    }
  }
  pub fn nfds(&mut self) -> usize {
    (unsafe { mio_nfds(self.0) } as usize)
  }
  pub fn pollfd(&mut self, pfds: &mut [libc::pollfd], events: i16) 
    -> Result<usize, String> {
    let n = unsafe { mio_pollfd(self.0, pfds.as_mut_ptr(), events as i32) };
    if n < 0 {
      Err("mio_pollfd failed".to_string())
    } else {
      Ok(n as usize)
    }
  }
  pub fn revents(&mut self, pfds: &mut [libc::pollfd]) -> Result<i32, String> {
    let rev = unsafe { mio_revents(self.0, pfds.as_mut_ptr()) };
    if rev < 0 {
      Err("mio_revents failed".to_string())
    } else {
      Ok(rev)
    }
  }
  fn eof(&mut self) -> i32 {
    (unsafe { mio_eof(self.0) })
  }
  pub fn write(&mut self, buf: &[u8]) -> Result<usize, String> {
    let ptr = buf.as_ptr() as *const c_void;
    let n = buf.len();
    let written = unsafe { mio_write(self.0, ptr, n) };
    if (written < 1 && self.eof() != 0) {
      Err("MIDI EOF".to_string())
    } else {
      Ok(written)
    }
  }
  pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, String> {
    let ptr = buf.as_mut_ptr() as *mut c_void;
    let n = buf.len();
    let read_bytes = unsafe { mio_read(self.0, ptr, n) };
    if read_bytes < 1 && self.eof() != 0 {
      Err("MIDI EOF".to_string())
    } else {
      Ok(read_bytes)
    }
  }
}

impl Drop for Mio {
  fn drop(&mut self) {
    unsafe { mio_close(self.0) };
  }
}
