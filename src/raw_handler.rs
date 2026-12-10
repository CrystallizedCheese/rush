

use std::os::fd::AsFd;

use nix::sys::termios::{self, OutputFlags, SetArg, Termios};

pub fn enable_raw_mode() -> nix::Result<Termios> {
    let stdin = std::io::stdin();
    let fd = stdin.as_fd();

    let original = termios::tcgetattr(fd)?;

    let mut raw = original.clone();
    termios::cfmakeraw(&mut raw);

    raw.output_flags |= OutputFlags::OPOST | OutputFlags::ONLCR;

    termios::tcsetattr(fd, SetArg::TCSANOW, &raw)?;

    Ok(original)
}

pub fn disable_raw_mode(original: &Termios) -> nix::Result<()> {
    let stdin = std::io::stdin();

    termios::tcsetattr(
        stdin.as_fd(), 
        SetArg::TCSANOW, 
        original)
}