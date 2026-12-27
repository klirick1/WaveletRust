use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
mod detector;
mod devices;
mod settings;
mod presets;
mod web;
mod metrics;
mod update;

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn stop_handler(_: i32) { STOP.store(true, Ordering::Relaxed); }
fn install_stop_handlers() {
    unsafe extern "C" { fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize; }
    unsafe { signal(2, stop_handler); signal(15, stop_handler); }
}

#[derive(Default)]
struct Retry {
    failures: u32,
    next: Option<Instant>,
}

#[derive(Default)]
struct SessionDebounce {
    current: Option<u32>,
    missing: u8,
}
impl SessionDebounce {
    fn update(&mut self, observed: Option<u32>, enabled: bool) -> Option<u32> {
        if !enabled {
            *self = Self::default();
        } else if let Some(id) = observed {
            self.current = Some(id);
            self.missing = 0;
        } else if self.current.is_some() {
            self.missing = self.missing.saturating_add(1);
            if self.missing >= 3 { *self = Self::default(); }
        }
        self.current
    }
}
impl Retry {
    fn ready(&self) -> bool { self.next.is_none_or(|t| Instant::now() >= t) }
    fn fail(&mut self) {
        self.failures = self.failures.saturating_add(1);
        let seconds = (1u64 << self.failures.min(5)).min(30);
        self.next = Some(Instant::now() + Duration::from_secs(seconds));
    }
    fn reset(&mut self) { *self = Self::default(); }
}

struct Bridge {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Bridge {
    fn start(path: &str, session: Option<u32>, takeover: bool) -> io::Result<Self> {
        let mut command = Command::new(path);
        // Android app_process requires a valid working directory.
        command.current_dir("/");
        if let Some(id) = session {
            command.arg(id.to_string());
            if takeover { command.arg("101"); }
        }
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let input = child.stdin.take().ok_or_else(|| io::Error::other("missing stdin"))?;
        let output = BufReader::new(child.stdout.take().ok_or_else(|| io::Error::other("missing stdout"))?);
        let mut bridge = Self { child, input, output };
        let ready = bridge.read_line()?;
        if ready != "OK ready" {
            return Err(io::Error::other(format!("bridge initialization: {ready}")));
        }
        Ok(bridge)
    }

    fn read_line(&mut self) -> io::Result<String> {
        let mut line = String::new();
        if self.output.read_line(&mut line)? == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "bridge exited"));
        }
        Ok(line.trim().to_owned())
    }

    fn command(&mut self, cmd: &str) -> io::Result<()> {
        if cmd.contains(['\n', '\r']) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid command"));
        }
        writeln!(self.input, "{cmd}")?;
        self.input.flush()?;
        let reply = self.read_line()?;
        if reply == "OK" { Ok(()) } else { Err(io::Error::other(reply)) }
    }

    fn capabilities(&mut self) -> io::Result<String> {
        writeln!(self.input, "caps")?;
        self.input.flush()?;
        self.read_line()
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = writeln!(self.input, "off\nquit");
        let _ = self.input.flush();
        for _ in 0..20 {
            if matches!(self.child.try_wait(), Ok(Some(_))) { return; }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn main() -> io::Result<()> {
    install_stop_handlers();
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--web-update-worker") {
        update::worker();
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("--dashboard") {
        let path = std::path::PathBuf::from(args.get(2).map(String::as_str).unwrap_or("wavelet.conf"));
        let bridge = args.get(3).map(String::as_str).unwrap_or("./waveletrust-audio-bridge").to_owned();
        let mut initial = match std::fs::read_to_string(&path) {
            Ok(text) => settings::Settings::parse(&text)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => settings::Settings::default(),
            Err(e) => return Err(e),
        };
        if args.iter().any(|arg| arg == "--safe-start") { initial.enabled = false; initial.takeover = false; }
        let shared: settings::Shared = std::sync::Arc::new(std::sync::Mutex::new((initial, "Waiting for audio".into())));
        let worker = shared.clone();
        let config_path = path.clone();
        let worker = std::thread::spawn(move || dashboard_worker(worker, &bridge, &config_path));
        eprintln!("Dashboard on http://127.0.0.1:8766");
        let result = web::run(shared, path);
        STOP.store(true, Ordering::Relaxed);
        let _ = worker.join();
        return result;
    }
    if args.get(1).map(String::as_str) == Some("--detect") {
        let package = args.get(2).map(String::as_str).unwrap_or("com.spotify.music");
        return monitor(package);
    }
    if args.get(1).map(String::as_str) == Some("--auto") {
        let package = args.get(2).map(String::as_str).unwrap_or("com.spotify.music");
        let path = args.get(3).map(String::as_str).unwrap_or("./waveletrust-audio-bridge");
        let takeover = args.iter().any(|a| a == "--takeover");
        return auto(package, path, takeover);
    }
    let path = std::env::args().nth(1).unwrap_or_else(|| "./waveletrust-audio-bridge".into());
    let mut bridge = Bridge::start(&path, None, false)?;
    eprintln!("Bridge ready. Enter on, off, band INDEX MILLIBELS, or quit.");
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line == "quit" { break; }
        match bridge.command(&line) {
            Ok(()) => println!("OK"),
            Err(e) => eprintln!("{e}"),
        }
    }
    Ok(())
}

fn dashboard_worker(shared: settings::Shared, path: &str, config_path: &std::path::Path) {
    let mut attached: Option<(u32, settings::Settings, Bridge)> = None;
    let mut last_target = None;
    let mut retry = Retry::default();
    let mut last_error = String::new();
    let mut bridge_failures = 0u32;
    let mut debounce = SessionDebounce::default();
    let mut last_route: Option<String> = None;
    let mut fallback_preset: Option<([i16; 31], [u8; 5])> = None;
    let mut next_route_check = Instant::now();
    while !STOP.load(Ordering::Relaxed) {
        if Instant::now() >= next_route_check {
            next_route_check = Instant::now() + Duration::from_secs(10);
            let route = devices::current_route();
            if route != last_route {
                let profile = route.as_deref().and_then(|d| devices::route_preset(config_path, d));
                let mut state = shared.lock().unwrap();
                if profile.is_some() && fallback_preset.is_none() {
                    fallback_preset = Some((state.0.bands, state.0.effects));
                }
                if let Some((bands, effects)) = profile.map(|p| (p.bands, p.effects)).or(fallback_preset) {
                    let mut updated = state.0.clone();
                    updated.bands = bands;
                    updated.effects = effects;
                    if settings::save(config_path, &updated).is_ok() {
                        state.0 = updated;
                        if route.as_deref().and_then(|d| devices::route_preset(config_path, d)).is_none() {
                            fallback_preset = None;
                        }
                    }
                }
                last_route = route;
            }
        }
        let config = shared.lock().unwrap().0.clone();
        if !config.enabled { bridge_failures = 0; retry.reset(); }
        let sessions = if config.enabled {
            Command::new("dumpsys").arg("media.audio_flinger").output().ok()
                .filter(|o| o.status.success())
                .map(|o| detector::active_media_sessions(&String::from_utf8_lossy(&o.stdout)))
                .unwrap_or_default()
        } else { Vec::new() };
        let next = debounce.update(sessions.first().copied(), config.enabled);
        if next != last_target {
            retry.reset();
            bridge_failures = 0;
            last_error.clear();
            last_target = next;
        }
        if attached.as_ref().map(|(id, _, _)| *id) != next {
            attached = None;
        }
        if let Some((id, previous, bridge)) = attached.as_mut() {
            if *previous != config {
                let old_gain = previous.channel_gains();
                let new_gain = config.channel_gains();
                let lower = (old_gain.0.min(new_gain.0), old_gain.1.min(new_gain.1));
                // Lower input gain before changing bands, and raise it afterward.
                let result = (|| -> io::Result<()> {
                    if lower != old_gain {
                        bridge.command(&format!("gain {} {}", lower.0, lower.1))?;
                    }
                    for (i, gain) in config.bands.iter().enumerate() {
                        if previous.bands[i] != *gain {
                            bridge.command(&format!("band {i} {gain}"))?;
                        }
                    }
                    if new_gain != lower {
                        bridge.command(&format!("gain {} {}", new_gain.0, new_gain.1))?;
                    }
                    if previous.effects != config.effects {
                        let e = config.effects;
                        bridge.command(&format!("effects {} {} {} {} {}", e[0], e[1], e[2], e[3], e[4]))?;
                    }
                    Ok(())
                })();
                if result.is_ok() {
                    *previous = config.clone();
                } else {
                    last_error = format!("Session {id}: failed to apply gain");
                    attached = None;
                    retry.fail();
                    bridge_failures = bridge_failures.saturating_add(1);
                }
            }
        }
        if let Some((_, _, b)) = attached.as_mut() {
            if !matches!(b.child.try_wait(), Ok(None)) {
                attached = None;
                last_error = "Bridge exited; retrying".into();
                retry.fail();
                bridge_failures = bridge_failures.saturating_add(1);
            }
        }
        let status = if !config.enabled { "EQ disabled".to_owned() }
        else if let Some(id) = next {
            if attached.is_none() && bridge_failures >= 3 {
                "Bridge stopped after repeated failures; disable and re-enable EQ to retry".into()
            } else if attached.is_none() && retry.ready() {
                let result = (|| -> io::Result<Bridge> {
                    let mut b = Bridge::start(path, Some(id), config.takeover)?;
                    let caps = b.capabilities()?;
                    let fields: Vec<_> = caps.split_whitespace().collect();
                    if fields.len() != 34 || fields[0] != "CAPS" {
                        return Err(io::Error::other("Expected 31 EQ bands"));
                    }
                    let min: i16 = fields[1].parse().map_err(|_| io::Error::other("Invalid EQ range"))?;
                    let max: i16 = fields[2].parse().map_err(|_| io::Error::other("Invalid EQ range"))?;
                    if config.bands.iter().any(|v| *v < min || *v > max) {
                        return Err(io::Error::other("Gain outside device range"));
                    }
                    let (left, right) = config.channel_gains();
                    b.command(&format!("gain {left} {right}"))?;
                    let e = config.effects;
                    b.command(&format!("effects {} {} {} {} {}", e[0], e[1], e[2], e[3], e[4]))?;
                    for (i, gain) in config.bands.iter().enumerate() {
                        b.command(&format!("band {i} {gain}"))?;
                    }
                    b.command("on")?;
                    Ok(b)
                })();
                match result {
                    Ok(b) => { retry.reset(); attached = Some((id, config.clone(), b)); format!("EQ active on session {id}") }
                    Err(e) => { bridge_failures = bridge_failures.saturating_add(1); last_error = format!("Session {id}: {e}"); retry.fail(); last_error.clone() },
                }
            } else if attached.is_some() { format!("EQ active on session {id}") }
            else { last_error.clone() }
        } else { "Waiting for active audio session".into() };
        shared.lock().unwrap().1 = status;
        for _ in 0..30 {
            if STOP.load(Ordering::Relaxed) { break; }
            if shared.lock().unwrap().0 != config { break; }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    drop(attached);
}

fn auto(package: &str, path: &str, takeover: bool) -> io::Result<()> {
    let mut attached: Option<(u32, Bridge)> = None;
    while !STOP.load(Ordering::Relaxed) {
        let sessions = Command::new("dumpsys").arg("media.audio_flinger").output()
            .ok().filter(|o| o.status.success())
            .map(|o| detector::active_sessions(&String::from_utf8_lossy(&o.stdout), package))
            .unwrap_or_default();
        let next = sessions.first().copied();
        if attached.as_ref().map(|(id, _)| *id) != next {
            attached = None;
            if let Some(id) = next {
                let result = (|| -> io::Result<Bridge> {
                    let mut b = Bridge::start(path, Some(id), takeover)?;
                    // Conservative demonstration preset: cut two bass bands.
                    b.command("band 0 -600")?;
                    b.command("band 1 -600")?;
                    b.command("on")?;
                    Ok(b)
                })();
                match result {
                    Ok(b) => { eprintln!("EQ attached to session {id}"); attached = Some((id, b)); }
                    Err(e) => eprintln!("Session {id}: {e}"),
                }
            }
        }
        if let Some((_, b)) = attached.as_mut() {
            if b.child.try_wait()?.is_some() { attached = None; }
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    Ok(())
}

fn monitor(package: &str) -> io::Result<()> {
    let mut current = None;
    while !STOP.load(Ordering::Relaxed) {
        // Detection only. Explicit manual mode is required to change EQ.
        let output = Command::new("dumpsys").arg("media.audio_flinger").output()?;
        if !output.status.success() {
            eprintln!("AudioFlinger dump failed");
            current = None;
        } else {
            let dump = String::from_utf8_lossy(&output.stdout);
            let sessions = detector::active_sessions(&dump, package);
            let next = sessions.first().copied();
            if next != current {
                current = next;
                eprintln!("Active {package} sessions: {sessions:?}");
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    Ok(())
}

#[cfg(test)]
mod retry_tests {
    use super::*;
    #[test]
    fn retry_delays_and_resets() {
        let mut retry = Retry::default();
        assert!(retry.ready());
        retry.fail();
        assert!(!retry.ready());
        for _ in 0..20 { retry.fail(); }
        assert!(retry.next.unwrap().duration_since(Instant::now()) <= Duration::from_secs(30));
        retry.reset();
        assert!(retry.ready());
    }
    #[test]
    fn session_debounce_handles_gaps_switch_and_disable() {
        let mut d = SessionDebounce::default();
        assert_eq!(d.update(Some(12), true), Some(12));
        assert_eq!(d.update(None, true), Some(12));
        assert_eq!(d.update(Some(12), true), Some(12));
        assert_eq!(d.update(Some(13), true), Some(13));
        assert_eq!(d.update(None, true), Some(13));
        assert_eq!(d.update(None, true), Some(13));
        assert_eq!(d.update(None, true), None);
        assert_eq!(d.update(Some(14), true), Some(14));
        assert_eq!(d.update(Some(14), false), None);
    }
}
