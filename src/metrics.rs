use std::{fs, sync::{Mutex, OnceLock}, time::{Duration, Instant}};

static CPU: OnceLock<Mutex<Option<(Instant, u64, u64, f64)>>> = OnceLock::new();

fn cpu_usage() -> Option<f64> {
    let state = CPU.get_or_init(|| Mutex::new(None));
    let mut previous = state.lock().ok()?;
    if let Some((at, _, _, value)) = *previous {
        if at.elapsed() < Duration::from_secs(1) { return Some(value); }
    }
    let stat = fs::read_to_string("/proc/stat").ok()?;
    let mut fields = stat.lines().next()?.split_whitespace();
    if fields.next()? != "cpu" { return None; }
    // guest time is already included in user/nice.
    let ticks: Vec<u64> = fields.take(8).map(str::parse).collect::<Result<_, _>>().ok()?;
    if ticks.len() < 4 { return None; }
    let total: u64 = ticks.iter().sum();
    let idle = ticks[3] + ticks.get(4).copied().unwrap_or(0);
    let value = previous.and_then(|(_, t, i, v)| {
        let delta = total.checked_sub(t)?;
        if delta == 0 { return Some(v); }
        let idle_delta = idle.checked_sub(i)?.min(delta);
        Some(100.0 * (delta - idle_delta) as f64 / delta as f64)
    }).unwrap_or(0.0);
    *previous = Some((Instant::now(), total, idle, value));
    Some(value)
}

fn memory_usage() -> Option<(u64, u64)> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    let read = |key: &str| info.lines().find_map(|l| l.strip_prefix(key))?
        .split_whitespace().next()?.parse::<u64>().ok();
    let total = read("MemTotal:")?;
    let available = read("MemAvailable:")?;
    Some((total.checked_sub(available)?, total))
}

pub fn json() -> String {
    let ram = memory_usage().map(|(used, total)| format!("{{\"usedKiB\":{used},\"totalKiB\":{total}}}"))
        .unwrap_or_else(|| "null".into());
    let cpu = cpu_usage().map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into());
    format!("{{\"ram\":{ram},\"cpuPercent\":{cpu}}}")
}
