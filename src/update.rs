use std::{fs, io, path::Path, process::{Command, Stdio}, sync::{Mutex, OnceLock}, time::{Duration, Instant}};
use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

const DATA: &str = "/data/adb/wavelet-rust";
const META: &str = "https://raw.githubusercontent.com/klirick1/WaveletRust/main/update.json";
const MODULE: &str = "/data/adb/modules/wavelet_rust";
pub fn version() -> String {
    installed().map(|v| v.0).unwrap_or_else(|| "Unknown".into())
}
static CHECK: OnceLock<Mutex<Option<(Instant, String)>>> = OnceLock::new();

fn field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    json.split_once(&format!("\"{key}\""))?.1.trim_start().strip_prefix(':').map(str::trim_start)
}
fn parse_metadata(json: &str) -> Option<(String, u32)> {
    let version = field(json, "version")?.strip_prefix('"')?.split_once('"')?.0;
    let numbers = version.strip_prefix('v')?;
    if numbers.len() > 30 || numbers.split('.').count() != 3 ||
        !numbers.split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) { return None; }
    let code = field(json, "versionCode")?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    Some((version.to_owned(), code))
}
fn installed() -> Option<(String, u32)> {
    let prop = fs::read_to_string(format!("{MODULE}/module.prop")).ok()?;
    let version = prop.lines().find_map(|l| l.strip_prefix("version="))?.to_owned();
    let code = prop.lines().find_map(|l| l.strip_prefix("versionCode="))?.parse().ok()?;
    Some((version, code))
}
fn download(url: &str, dest: Option<&Path>) -> io::Result<Vec<u8>> {
    let mut cmd = Command::new("curl");
    cmd.args(["--fail", "--location", "--silent", "--show-error", "--proto", "=https",
        "--proto-redir", "=https", "--connect-timeout", "10", "--max-time", "120",
        "--max-filesize", "20000000"]);
    if let Some(path) = dest { cmd.arg("--output").arg(path); }
    let out = cmd.arg(url).output()?;
    if !out.status.success() || out.stdout.len() > 8192 { return Err(io::Error::other("Download failed")); }
    Ok(out.stdout)
}
fn latest() -> Option<(String, u32)> {
    parse_metadata(std::str::from_utf8(&download(META, None).ok()?).ok()?)
}
fn check_result() -> String {
    match (installed(), latest()) {
        (Some((local, lc)), Some((remote, rc))) =>
            format!("{{\"installed\":\"{local}\",\"latest\":\"{remote}\",\"available\":{}}}", rc > lc),
        _ => "{\"error\":\"Unable to check GitHub release\"}".into(),
    }
}
pub fn check() -> String {
    let state = CHECK.get_or_init(|| Mutex::new(None));
    let mut guard = state.lock().unwrap();
    if let Some((at, value)) = guard.as_ref() {
        if at.elapsed() < Duration::from_secs(20) { return value.clone(); }
    }
    *guard = Some((Instant::now(), "{\"checking\":true}".into()));
    std::thread::spawn(move || {
        let result = check_result();
        *state.lock().unwrap() = Some((Instant::now(), result));
    });
    "{\"checking\":true}".into()
}
fn verify(dir: &Path, name: &str) -> io::Result<()> {
    let sums = fs::read(dir.join("SHA256SUMS.txt"))?;
    let sig = fs::read(dir.join("SHA256SUMS.txt.sig"))?;
    let key = VerifyingKey::from_bytes(include_bytes!("release-public-key.bin"))
        .map_err(|_| io::Error::other("Invalid key"))?;
    let sig = Signature::from_slice(&sig).map_err(|_| io::Error::other("Invalid signature"))?;
    key.verify_strict(&sums, &sig).map_err(|_| io::Error::other("Invalid signature"))?;
    let expected = std::str::from_utf8(&sums).ok().and_then(|s| s.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && parts.next().is_none()).then_some(hash)
    })).ok_or_else(|| io::Error::other("Missing checksum"))?;
    let mut file = fs::File::open(dir.join(name))?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    if !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(expected) { return Err(io::Error::other("Checksum mismatch")); }
    Ok(())
}
pub fn status() -> String {
    fs::read_to_string(format!("{DATA}/web-update-status")).unwrap_or_else(|_| "Idle".into())
}
fn report(msg: &str) { let _ = fs::write(format!("{DATA}/web-update-status"), msg); }
pub fn start() -> bool {
    // A detached process survives the daemon restart performed by Magisk promotion.
    Command::new("sh").args(["-c", "cd /; nohup /data/adb/modules/wavelet_rust/bin/wavelet-native-controller --web-update-worker </dev/null >/dev/null 2>&1 &"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .status().map_or(false, |s| s.success())
}
pub fn worker() {
    let dir = Path::new(DATA).join("verified-update");
    if fs::create_dir(&dir).is_err() { report("Update failed: another update is running or staging needs inspection"); return; }
    report("Checking release");
    let result = (|| -> io::Result<()> {
        let (version, code) = latest().ok_or_else(|| io::Error::other("Unable to check GitHub"))?;
        let (_, current) = installed().ok_or_else(|| io::Error::other("Installed version unknown"))?;
        if code <= current { report("No newer version available"); return Ok(()); }
        let name = format!("WaveletRust-magisk-{version}.zip");
        let base = format!("https://github.com/klirick1/WaveletRust/releases/download/{version}");
        report("Downloading update");
        for asset in ["SHA256SUMS.txt", "SHA256SUMS.txt.sig", &name] {
            download(&format!("{base}/{asset}"), Some(&dir.join(asset)))?;
        }
        report("Verifying signature and checksum");
        verify(&dir, &name)?;
        let zip = dir.join(&name);
        let prop = Command::new("/data/adb/magisk/busybox").args(["unzip", "-p"]).arg(&zip).arg("module.prop").output()?;
        if !prop.status.success() { return Err(io::Error::other("Cannot read module metadata")); }
        let prop = String::from_utf8_lossy(&prop.stdout);
        if !prop.contains("id=wavelet_rust") || !prop.lines().any(|l| l == format!("version={version}")) ||
            !prop.lines().any(|l| l == format!("versionCode={code}")) { return Err(io::Error::other("Module metadata mismatch")); }
        report("Installing through Magisk");
        if !Command::new("magisk").arg("--install-module").arg(zip).status()?.success() {
            return Err(io::Error::other("Magisk installation failed"));
        }
        report("Installed through Magisk; activation pending");
        Ok(())
    })();
    if let Err(e) = result { report(&format!("Update failed: {e}")); }
    let _ = fs::remove_dir_all(dir);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn metadata_validation() {
        assert_eq!(parse_metadata(r#"{"version":"v0.1.8","versionCode":9}"#), Some(("v0.1.8".into(), 9)));
        assert!(parse_metadata(r#"{"version":"../../bad","versionCode":9}"#).is_none());
    }
}
