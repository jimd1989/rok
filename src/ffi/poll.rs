use crate::ffi::sndio::{Mio, Sio};

pub struct Pfds {
 pub sio_nfds: usize, 
 pub mio_nfds: usize,
 pub pfds: Vec<libc::pollfd>, 
}

const STDIN_SIZE: usize = 1;
const STDIN_IDX: usize = 0;
const SNDIO_IDX: usize = 1;

impl Pfds {
  pub fn new(sio: &mut Sio, mut mio: Option<&mut Mio>) -> Self {
    let sio_nfds = sio.nfds();
    let mio_nfds = mio.as_mut().map(|ω| ω.nfds()).unwrap_or(0);
    let empty = libc::pollfd { fd: -1, events: 0, revents: 0};
    let mut pfds = vec![empty; STDIN_SIZE + sio_nfds + mio_nfds];
    pfds[STDIN_IDX] = libc::pollfd {
      fd: libc::STDIN_FILENO,
      events: libc::POLLIN,
      revents: 0,
    };
    Self { sio_nfds, mio_nfds, pfds }
  }
  pub fn poll(&mut self, sio: &mut Sio, mio: Option<&mut Mio>) 
    -> Result<i32, String> {
    let sio_nfds = sio.pollfd(&mut self.pfds[SNDIO_IDX..], libc::POLLOUT)?;
    let mio_offset = SNDIO_IDX + self.sio_nfds;
    let mio_mask = libc::POLLIN | libc::POLLOUT;
    let mio_nfds = match mio {
      Some(ω) => ω.pollfd(&mut self.pfds[mio_offset..], mio_mask)?,
      None => 0,
    };
    let nfds = (STDIN_SIZE + sio_nfds + mio_nfds) as libc::nfds_t;
    let polled = unsafe { libc::poll(self.pfds.as_mut_ptr(), nfds, -1) };
    if polled < 0 {
      return Err("poll() failed".to_string());
    }
    Ok(polled)
  }
  pub fn is_stdin_ready(&self) -> bool {
    let rev = self.pfds[STDIN_IDX].revents;
    let bad_mask = libc::POLLHUP | libc::POLLERR | libc::POLLNVAL;
    if (rev & bad_mask) != 0 {
      false 
    } else {
      ((rev & libc::POLLIN) != 0)
    }
  }
  pub fn is_sndio_ready(&mut self, sio: &mut Sio) -> Result<bool, String> {
    let rev = sio.revents(&mut self.pfds[SNDIO_IDX..])? as i16;
    if (rev & libc::POLLHUP) != 0 {
      Err("Audio disconnected".to_string())
    } else {
      Ok((rev & libc::POLLOUT) != 0)
    }
  }
  pub fn is_midi_in_ready(&mut self, mio: &mut Mio) -> Result<bool, String> {
    let mio_offset = SNDIO_IDX + self.sio_nfds;
    let rev = mio.revents(&mut self.pfds[mio_offset..])? as i16;
    if (rev & libc::POLLHUP) != 0 {
      Err("MIDI disconnected".to_string())
    } else {
      Ok((rev & libc::POLLIN) != 0)
    }
  }
  pub fn is_midi_out_ready(&mut self, mio: &mut Mio) -> Result<bool, String> {
    let mio_offset = SNDIO_IDX + self.sio_nfds;
    let rev = mio.revents(&mut self.pfds[mio_offset..])? as i16;
    if (rev & libc::POLLHUP) != 0 {
      Err("MIDI disconnected".to_string())
    } else {
      Ok((rev & libc::POLLOUT) != 0)
    }
  }
}
