//! Non-X11 stub for the optional `--gui` window mode.

use bareweb_agent::BrowserSession;

pub fn run_gui(_session: &mut BrowserSession, _initial_url: Option<&str>) -> Result<(), String> {
    Err("--gui requires an X11 display (Linux); use --headless on Windows".into())
}
