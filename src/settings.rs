use std::{fs, io, path::{Path, PathBuf}, sync::{Arc, Mutex}};

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub takeover: bool,
    pub bands: [i16; 5], // millibels, 0.1 dB increments in the UI
}

impl Default for Settings {
    fn default() -> Self { Self { enabled: false, takeover: false, bands: [0; 5] } }
}

pub type Shared = Arc<Mutex<(Settings, String)>>;

impl Settings {
    pub fn parse(text: &str) -> io::Result<Self> {
        let bad = || io::Error::new(io::ErrorKind::InvalidInput, "invalid settings");
        let mut s = Self::default();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let (key, val) = line.split_once('=').ok_or_else(bad)?;
            match key {
                "enabled" => s.enabled = val.parse().map_err(|_| bad())?,
                "takeover" => s.takeover = val.parse().map_err(|_| bad())?,
                "bands" => {
                    let values: Vec<i16> = val.split(',').map(|v| v.parse()).collect::<Result<_, _>>().map_err(|_| bad())?;
                    s.bands = values.try_into().map_err(|_| bad())?;
                    if s.bands.iter().any(|v| !(-1500..=1500).contains(v)) { return Err(bad()); }
                }
                _ => return Err(bad()),
            }
        }
        // Enabling EQ always requests control from AudioFX.
        s.takeover = s.enabled;
        Ok(s)
    }
    pub fn serialize(&self) -> String {
        format!("enabled={}\ntakeover={}\nbands={}\n", self.enabled, self.takeover,
            self.bands.map(|v| v.to_string()).join(","))
    }
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let tmp: PathBuf = path.with_extension("tmp");
    fs::write(&tmp, settings.serialize())?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_validation() {
        let s = Settings { enabled: true, takeover: false, bands: [-600,0,100,0,0] };
        let parsed = Settings::parse(&s.serialize()).unwrap();
        assert!(parsed.enabled && parsed.takeover);
        assert_eq!(parsed.bands, s.bands);
        assert!(!Settings::parse("enabled=false\ntakeover=true").unwrap().takeover);
        assert!(Settings::parse("bands=9999,0,0,0,0").is_err());
    }
}
