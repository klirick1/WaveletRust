use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub bands: [i16; 31],
    pub effects: Option<[u8; 5]>,
}
pub type Presets = BTreeMap<String, Preset>;

impl Preset {
    fn encode(&self) -> String {
        let bands = self.bands.map(|n| n.to_string()).join(",");
        match self.effects {
            Some(fx) => format!("{bands};{}", fx.map(|n| n.to_string()).join(",")),
            None => bands,
        }
    }
    fn decode(text: &str) -> io::Result<Self> {
        let (bands, effects) = text.split_once(';').map_or((text, None), |(b, e)| (b, Some(e)));
        let mut input = format!("bands={bands}");
        if let Some(fx) = effects { input.push_str(&format!("\neffects={fx}")); }
        let settings = crate::settings::Settings::parse(&input)?;
        Ok(Self { bands: settings.bands, effects: effects.map(|_| settings.effects) })
    }
}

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
        map.insert(name.to_owned(), Preset::decode(values)?);
    }
    Ok(map)
}

pub fn action(path: &Path, body: &str) -> io::Result<String> {
    let parts: Vec<_> = body.trim().split('|').collect();
    if parts.len() != 4 { return Err(io::ErrorKind::InvalidInput.into()); }
    let (op, old, name, bands) = (parts[0], parts[1], parts[2], parts[3]);
    let mut map = load(path)?;
    match op {
        "load" => return map.get(old).map(Preset::encode).ok_or(io::ErrorKind::NotFound.into()),
        "save" if valid_name(name) && (map.contains_key(name) || map.len() < 32) => {
            let values = Preset::decode(bands)?;
            map.insert(name.to_owned(), values);
        }
        "rename" if valid_name(name) && !map.contains_key(name) => {
            let values = map.remove(old).ok_or(io::ErrorKind::NotFound)?;
            map.insert(name.to_owned(), values);
        }
        "delete" if map.remove(old).is_some() => {}
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    }
    let text: String = map.iter().map(|(n, b)| format!("{}|{}\n", n, b.encode())).collect();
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
    #[test]
    fn preset_effects_and_legacy_format() {
        let old = Preset::decode("0,0,0,0,0").unwrap();
        assert_eq!(old.effects, None);
        let text = format!("{};1,2,3,4,5", [0; 31].map(|n: i16| n.to_string()).join(","));
        let preset = Preset::decode(&text).unwrap();
        assert_eq!(preset.effects, Some([1,2,3,4,5]));
        assert_eq!(Preset::decode(&preset.encode()).unwrap(), preset);
        assert!(Preset::decode("0,0,0,0,0;0,0,0,0,11").is_err());
    }
}
