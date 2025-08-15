#![windows_subsystem = "windows"]

#[macro_use]
extern crate log;

use anyhow::Result;
use clap::Parser;

#[cfg(target_os = "windows")]
use winapi::um::wincon::{AttachConsole, ATTACH_PARENT_PROCESS};

mod app;
mod configuration;
mod input_source;
mod logging;
mod platform;
mod usb;

/// On Windows, re-attach the console, if parent process has the console. This allows
/// to see the log output when run from the command line.
fn attach_console() {
    #[cfg(target_os = "windows")]
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> Result<()> {
    attach_console();

    let app = app::App::new()?;
    app.run()?;
    Ok(())
}