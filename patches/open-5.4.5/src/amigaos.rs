//! AmigaOS 4: URLOpen (C:URLOpen, in the base system since 4.1 Update 1)
//! hands a URL to the browser chosen in the URL preferences. Added for
//! librespot-play.
use std::{ffi::OsStr, process::Command};

pub fn commands<T: AsRef<OsStr>>(path: T) -> Vec<Command> {
    let mut cmd = Command::new("URLOpen");
    cmd.arg(path.as_ref());
    vec![cmd]
}

pub fn with_command<T: AsRef<OsStr>>(path: T, app: impl Into<String>) -> Command {
    let mut cmd = Command::new(app.into());
    cmd.arg(path.as_ref());
    cmd
}
