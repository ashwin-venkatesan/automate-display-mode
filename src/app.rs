//
// Copyright © 2020 Haim Gelfenbeyn
// This code is licensed under MIT license (see LICENSE.txt for details)
//

use anyhow::{Context, Result};

use crate::configuration::{Configuration, SwitchDirection};
use crate::logging;
use crate::usb;
use crate::platform::{wake_displays, PnPDetect};
use std::{thread, time};
use std::process::Command;
use winapi::um::winuser::{mouse_event, MOUSEEVENTF_MOVE};

pub struct App {
    config: Configuration,
}

impl usb::UsbCallback for App {
    #[allow(unused_must_use)]
    fn device_added(&self, device_id: &str) {
        debug!("Detected device change. Added device: {:?}", device_id);
        if device_id == self.config.usb_device {
            info!("Monitored device ({:?}) is connected", &self.config.usb_device);
            if cfg!(target_os = "windows") {
                Command::new("cmd")
                    .args(["/C", "C:\\Windows\\System32\\DisplaySwitch.exe /extend"])
                    .output()
            } else {
                Command::new("sh")
                    .arg("-c")
                    .arg("C:\\Windows\\System32\\DisplaySwitch.exe /extend")
                    .output()
            };
        }
    }

    fn device_removed(&self, device_id: &str) {
        debug!("Detected device change. Removed device: {:?}", device_id);
        if device_id == self.config.usb_device {
            info!("Monitored device is ({:?}) is disconnected", &self.config.usb_device);
            if cfg!(target_os = "windows") {
                Command::new("cmd")
                    .args(["/C", "C:\\Windows\\System32\\DisplaySwitch.exe /internal"])
                    .output()
            } else {
                Command::new("sh")
                    .arg("-c")
                    .arg("C:\\Windows\\System32\\DisplaySwitch.exe /internal")
                    .output()
            };
        }
    }
}

impl App {
    pub fn new() -> Result<Self> {
        logging::init_logging(true).context("failed to initialize logging")?;
        info!(
            "display-switch v{version}",
            version = env!("CARGO_PKG_VERSION"),
        );
        let config = Configuration::load().context("failed to load configuration")?;

        Ok(Self { config })
    }

    pub fn run(self) -> Result<()> {
        let pnp_detector = PnPDetect::new(Box::new(self));
        pnp_detector.detect()?;
        
        Ok(())
    }
}