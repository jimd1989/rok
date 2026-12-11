use crate::audio::dsp::Dsp;
use crate::parse::cmd::Cmd;

pub fn eval_cmds(dsp: &mut Dsp, cmds: &[Cmd]) {
  let envs = &mut dsp.envs;
  for c in cmds.iter() {
    match c {
      NoteOn => { envs.on(0) }
      NoteOff => { envs.off(0) }
    }
  }
}
