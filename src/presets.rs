use std::{collections::BTreeMap, fs, io, path::Path};

pub type Presets = BTreeMap<String, [i16; 31]>;

pub fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_')
}

pub fn load(path: &Path) -> io::Result<Presets> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Presets::new()),
        Err(e) => return Err(e),
    };
    let mut map = Presets::new();
    for line in text.lines() {
        let (name, values) = line.split_once('|').ok_or(io::ErrorKind::InvalidData)?;
        if !valid_name(name) { return Err(io::ErrorKind::InvalidData.into()); }
        let bands = crate::settings::Settings::parse(&format!("bands={values}"))?.bands;
        map.insert(name.to_owned(), bands);
    }
    Ok(map)
}

pub fn action(path: &Path, body: &str) -> io::Result<String> {
    let parts: Vec<_> = body.trim().split('|').collect();
    if parts.len() != 4 { return Err(io::ErrorKind::InvalidInput.into()); }
    let (op, old, name, bands) = (parts[0], parts[1], parts[2], parts[3]);
    let mut map = load(path)?;
    match op {
        "load" => return map.get(old).map(|v| v.map(|n| n.to_string()).join(",")).ok_or(io::ErrorKind::NotFound.into()),
        "save" if valid_name(name) && (map.contains_key(name) || map.len() < 32) => {
            let values = crate::settings::Settings::parse(&format!("bands={bands}"))?.bands;
            map.insert(name.to_owned(), values);
        }
        "rename" if valid_name(name) && !map.contains_key(name) => {
            let values = map.remove(old).ok_or(io::ErrorKind::NotFound)?;
            map.insert(name.to_owned(), values);
        }
        "delete" if map.remove(old).is_some() => {}
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    }
    let text: String = map.iter().map(|(n, b)| format!("{}|{}\n", n, b.map(|v| v.to_string()).join(","))).collect();
    let tmp = path.with_extension("presets-tmp");
    fs::write(&tmp, text)?;
    fs::rename(tmp, path)?;
    Ok("Saved".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preset_lifecycle() {
        let path = std::env::temp_dir().join(format!("wavelet-test-{}.presets", std::process::id()));
        let _ = fs::remove_file(&path);
        action(&path, "save||Bass|-600,-600,0,0,0").unwrap();
        assert_eq!(action(&path, "load|Bass||").unwrap().split(',').count(), 31);
        action(&path, "rename|Bass|Low|").unwrap();
        assert!(action(&path, "save||bad|9999,0,0,0,0").is_err());
        action(&path, "delete|Low||").unwrap();
        fs::remove_file(path).unwrap();
    }
}
