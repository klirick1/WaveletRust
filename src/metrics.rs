use std::{fs, sync::{Mutex, OnceLock}, time::Instant};

// Track process identities across samples to handle bridge restarts and PID reuse.
type Samples = Vec<(u32, u64, u64)>;
static CPU: OnceLock<Mutex<Option<(Instant, Samples)>>> = OnceLock::new();

fn process_stat(stat: &str) -> Option<(u64, u64)> {
    // comm may contain spaces and parentheses. Fields after the final ')' start at state.
    let fields: Vec<_> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    let user = fields.get(11)?.parse::<u64>().ok()?;
    let system = fields.get(12)?.parse::<u64>().ok()?;
    let start = fields.get(19)?.parse::<u64>().ok()?;
    Some((user.checked_add(system)?, start))
}

fn collect() -> Option<(Samples, u64)> {
    let mut samples = Vec::new();
    let mut pss_kib = 0;
    let me = std::process::id();
    for entry in fs::read_dir("/proc").ok()?.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let dir = entry.path();
        if pid != me {
            let Ok(cmd) = fs::read(dir.join("cmdline")) else { continue };
            let args: Vec<_> = cmd.split(|b| *b == 0).collect();
            if !args.iter().any(|a| *a == b"org.waveletrust.EqualizerBridge") { continue; }
            // Only count our app_process invocation, not unrelated Java processes.
            if !args.first().is_some_and(|a| a.ends_with(b"/app_process") || a.ends_with(b"/app_process64")) { continue; }
        }
        let Some((ticks, start)) = fs::read_to_string(dir.join("stat")).ok().and_then(|s| process_stat(&s)) else { continue };
        samples.push((pid, start, ticks));
        if let Some(pss) = fs::read_to_string(dir.join("smaps_rollup")).ok()
            .and_then(|s| s.lines().find_map(|l| l.strip_prefix("Pss:")?.split_whitespace().next()?.parse::<u64>().ok())) {
            pss_kib += pss;
        } else {
            // RSS fallback when smaps_rollup is unavailable.
            pss_kib += fs::read_to_string(dir.join("status")).ok()
                .and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<u64>().ok()))
                .unwrap_or(0);
        }
    }
    Some((samples, pss_kib))
}

fn cpu_percent(old: &Samples, new: &Samples, elapsed: f64, ticks_per_second: u64) -> Option<f64> {
    if elapsed <= 0.0 || ticks_per_second == 0 { return None; }
    let ticks: u64 = new.iter().map(|(pid, start, ticks)| {
        old.iter().find(|(p, s, _)| p == pid && s == start)
            .map_or(0, |(_, _, previous)| ticks.saturating_sub(*previous))
    }).sum();
    Some(100.0 * ticks as f64 / ticks_per_second as f64 / elapsed)
}

pub fn json() -> String {
    unsafe extern "C" { fn sysconf(name: i32) -> i64; }
    // _SC_CLK_TCK is 6 on Android and Linux.
    let hz = unsafe { sysconf(6) };
    let Some((samples, ram)) = collect() else { return "{\"ramKiB\":null,\"cpuPercent\":null}".into() };
    let state = CPU.get_or_init(|| Mutex::new(None));
    let mut previous = state.lock().unwrap();
    let now = Instant::now();
    let cpu = previous.as_ref().and_then(|(at, old)|
        cpu_percent(old, &samples, now.duration_since(*at).as_secs_f64(), hz.max(0) as u64));
    *previous = Some((now, samples));
    let cpu = cpu.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into());
    format!("{{\"ramKiB\":{ram},\"cpuPercent\":{cpu}}}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_stat_with_spaces() {
        let stat = "42 (wavelet (test)) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19";
        assert_eq!(process_stat(stat), Some((23, 19)));
    }
    #[test]
    fn cpu_ignores_reused_pids() {
        assert_eq!(cpu_percent(&vec![(1, 5, 20)], &vec![(1, 5, 120), (2, 1, 300)], 1.0, 100), Some(100.0));
        assert_eq!(cpu_percent(&vec![(1, 5, 20)], &vec![(1, 6, 120)], 1.0, 100), Some(0.0));
    }
}
