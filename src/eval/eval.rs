use crate::audio::dsp::Dsp;
use crate::parse::cmd::Cmd;

pub fn eval_cmds(dsp: &mut Dsp, cmds: &[Cmd]) {
  let envs = &mut dsp.envs;
  for c in cmds.iter() {
    match c {
      Cmd::NoteOn { .. } => { envs.on(0) }
      Cmd::NoteOff { .. } => { envs.off(0) }
    }
  }
}
