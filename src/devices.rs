use std::{fs, io, path::Path};

pub fn route_name(dump: &str) -> Option<String> {
    dump.lines().find_map(|line| {
        let name = line.trim().strip_prefix("mBluetoothName=")?.trim();
        valid_name(name).then(|| name.to_owned())
    })
}

pub fn current_route() -> Option<String> {
    let out = std::process::Command::new("dumpsys").arg("audio").output().ok()?;
    if !out.status.success() { return None; }
    route_name(&String::from_utf8_lossy(&out.stdout))
}

pub fn route_preset(path: &Path, device: &str) -> Option<crate::settings::Settings> {
    let name = load(&path.with_extension("devices")).ok()?.remove(device)?;
    let preset = crate::presets::load(&path.with_extension("presets")).ok()?.remove(&name)?;
    Some(crate::settings::Settings { bands: preset.bands, effects: preset.effects.unwrap_or_default(), ..Default::default() })
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 128 && name != "null" &&
        !name.chars().any(|c| c.is_control() || c == '|')
}

pub fn json_string(s: &str) -> String {
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"")
        .replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t");
    format!("\"{escaped}\"")
}

pub fn assignment_json(path: &Path) -> io::Result<String> {
    let route = current_route();
    let map = load(&path.with_extension("devices"))?;
    let preset = route.as_ref().and_then(|r| map.get(r));
    Ok(format!("{{\"name\":{},\"preset\":{}}}",
        route.as_deref().map(json_string).unwrap_or_else(|| "null".into()),
        preset.map(|p| json_string(p)).unwrap_or_else(|| "null".into())))
}

pub fn assign_current(path: &Path, body: &str) -> io::Result<()> {
    let (device, preset) = body.split_once('|').ok_or(io::ErrorKind::InvalidInput)?;
    if current_route().as_deref() != Some(device) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if !preset.is_empty() && !crate::presets::load(&path.with_extension("presets"))?.contains_key(preset) {
        return Err(io::ErrorKind::NotFound.into());
    }
    assign(&path.with_extension("devices"), device, preset)
}

pub fn load(path: &Path) -> io::Result<std::collections::BTreeMap<String, String>> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(e) => return Err(e),
    };
    let mut map = std::collections::BTreeMap::new();
    for line in text.lines() {
        let (device, preset) = line.split_once('|').ok_or(io::ErrorKind::InvalidData)?;
        if !valid_name(device) || !crate::presets::valid_name(preset) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        map.insert(device.to_owned(), preset.to_owned());
    }
    Ok(map)
}

pub fn assign(path: &Path, device: &str, preset: &str) -> io::Result<()> {
    if !valid_name(device) || (!preset.is_empty() && !crate::presets::valid_name(preset)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut map = load(path)?;
    if preset.is_empty() { map.remove(device); } else { map.insert(device.into(), preset.into()); }
    let text: String = map.iter().map(|(d, p)| format!("{d}|{p}\n")).collect();
    let tmp = path.with_extension("devices-tmp");
    fs::write(&tmp, text)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_route_and_assignments() {
        assert_eq!(route_name("  mBluetoothName=Lenovo EA230").as_deref(), Some("Lenovo EA230"));
        assert_eq!(route_name("mBluetoothName=null"), None);
        let path = std::env::temp_dir().join(format!("wavelet-devices-{}", std::process::id()));
        let _ = fs::remove_file(&path);
        assign(&path, "Lenovo EA230", "Bass").unwrap();
        assert_eq!(load(&path).unwrap().get("Lenovo EA230").unwrap(), "Bass");
        assign(&path, "Lenovo EA230", "").unwrap();
        assert!(load(&path).unwrap().is_empty());
        fs::remove_file(path).unwrap();
    }
}
