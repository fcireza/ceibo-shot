//! `/usr/lib/ceibo-shot/install-update`: installed by the `.deb` and `.rpm` (root, 0755) and run
//! as root by `pkexec`. See `helper`.

#[cfg(unix)]
mod helper;

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    use std::sync::Arc;

    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

    // pkexec passes the caller's umask on: what the package manager writes must stay readable.
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o022));
    let scratch = Arc::new(helper::Scratch::default());
    if let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGHUP, SIGINT, SIGTERM]) {
        let scratch = Arc::clone(&scratch);
        std::thread::spawn(move || {
            if signals.forever().next().is_some() {
                helper::interrupt(&scratch);
            }
        });
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    std::process::ExitCode::from(helper::run(
        &helper::System::installed(),
        &args,
        &mut std::io::stdin().lock(),
        &mut std::io::stderr(),
        &scratch,
    ))
}

#[cfg(not(unix))]
fn main() -> std::process::ExitCode {
    eprintln!("the update helper only runs on Linux");
    std::process::ExitCode::FAILURE
}
