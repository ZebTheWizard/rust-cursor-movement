use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::io;

pub struct RawModeGuard;
pub struct HideGuard;
pub struct AlternateScreenGuard;

impl RawModeGuard {
    pub fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(RawModeGuard)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

impl HideGuard {
    pub fn new() -> io::Result<Self> {
        execute!(io::stdout(), Hide)?;
        Ok(HideGuard)
    }
}

impl Drop for HideGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show);
    }
}

impl AlternateScreenGuard {
    pub fn new() -> io::Result<Self> {
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(AlternateScreenGuard)
    }
}

impl Drop for AlternateScreenGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}
