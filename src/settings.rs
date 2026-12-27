use std::{fs, io, path::{Path, PathBuf}, sync::{Arc, Mutex}};

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub takeover: bool,
    pub preamp: i16, // millibels
    pub balance: i16, // negative favors left, positive favors right
    pub effects: [u8; 5], // clarity, ambience, surround, dynamic, bass
    pub bands: [i16; 31], // millibels
}

impl Default for Settings {
    fn default() -> Self { Self { enabled: false, takeover: false, preamp: 0, balance: 0, effects: [0; 5], bands: [0; 31] } }
}

pub type Shared = Arc<Mutex<(Settings, String)>>;

impl Settings {
    pub fn channel_gains(&self) -> (i16, i16) {
        // FxSound-style Dynamic Boost curve, in millibels.
        const BOOST_MB: [i16; 11] = [0, 160, 310, 470, 660, 1000, 1160, 1160, 1160, 1160, 1160];
        let boost = BOOST_MB[usize::from(self.effects[3].min(10))];
        let headroom = if boost > 0 { self.bands.iter().copied().max().unwrap_or(0).max(0) } else { 0 };
        let gain = (self.preamp + boost - headroom).clamp(-2000, 2000);
        (gain - self.balance.max(0), gain + self.balance.min(0))
    }

    pub fn parse(text: &str) -> io::Result<Self> {
        let bad = || io::Error::new(io::ErrorKind::InvalidInput, "invalid settings");
        let mut s = Self::default();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let (key, val) = line.split_once('=').ok_or_else(bad)?;
            match key {
                "enabled" => s.enabled = val.parse().map_err(|_| bad())?,
                "takeover" => s.takeover = val.parse().map_err(|_| bad())?,
                "preamp" => {
                    s.preamp = val.parse().map_err(|_| bad())?;
                    if !(-2000..=2000).contains(&s.preamp) { return Err(bad()); }
                }
                "balance" => {
                    s.balance = val.parse().map_err(|_| bad())?;
                    if !(-2000..=2000).contains(&s.balance) { return Err(bad()); }
                }
                "effects" => {
                    let values: Vec<u8> = val.split(',').map(|v| v.parse()).collect::<Result<_, _>>().map_err(|_| bad())?;
                    s.effects = values.try_into().map_err(|_| bad())?;
                    if s.effects.iter().any(|v| *v > 10) { return Err(bad()); }
                }
                "bands" => {
                    let values: Vec<i16> = val.split(',').map(|v| v.parse()).collect::<Result<_, _>>().map_err(|_| bad())?;
                    if values.len() == 5 {
                        // Map the legacy EQ gains to the nearest logarithmic cutoff.
                        let old_hz = [60.0_f64, 230.0, 910.0, 3600.0, 14000.0];
                        for i in 0..31 {
                            let hz = 20.0 * 1000.0_f64.powf(i as f64 / 30.0);
                            let j = (0..5).min_by(|&a, &b| (hz / old_hz[a]).ln().abs()
                                .total_cmp(&(hz / old_hz[b]).ln().abs())).unwrap();
                            s.bands[i] = values[j];
                        }
                    } else {
                        s.bands = values.try_into().map_err(|_| bad())?;
                    }
                    if s.bands.iter().any(|v| !(-1200..=1200).contains(v)) { return Err(bad()); }
                }
                _ => return Err(bad()),
            }
        }
        // Enabling EQ always requests control from AudioFX.
        s.takeover = s.enabled;
        Ok(s)
    }
    pub fn serialize(&self) -> String {
        format!("enabled={}\ntakeover={}\npreamp={}\nbalance={}\neffects={}\nbands={}\n", self.enabled, self.takeover, self.preamp, self.balance,
            self.effects.map(|v| v.to_string()).join(","),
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
        let mut s = Settings { enabled: true, takeover: false, preamp: -350, ..Settings::default() };
        s.bands[0] = -600;
        s.bands[2] = 100;
        let parsed = Settings::parse(&s.serialize()).unwrap();
        assert!(parsed.enabled && parsed.takeover);
        assert_eq!(parsed.preamp, -350);
        assert_eq!(parsed.bands, s.bands);
        assert!(!Settings::parse("enabled=false\ntakeover=true").unwrap().takeover);
        assert!(Settings::parse("bands=9999,0,0,0,0").is_err());
    }
    #[test]
    fn manual_preamp_validation() {
        assert_eq!(Settings::parse("bands=0,0,0,0,0").unwrap().preamp, 0);
        assert_eq!(Settings::parse("preamp=600").unwrap().preamp, 600);
        assert_eq!(Settings::parse("preamp=2000").unwrap().preamp, 2000);
        assert!(Settings::parse("preamp=2001").is_err());
        assert!(Settings::parse("preamp=-2001").is_err());
        assert_eq!(Settings::parse("balance=-1200").unwrap().balance, -1200);
        assert_eq!(Settings::parse("bands=0,0,0,0,0").unwrap().balance, 0);
        assert_eq!(Settings::parse("balance=-2000").unwrap().balance, -2000);
        assert!(Settings::parse("balance=2001").is_err());
    }
    #[test]
    fn balance_attenuates_opposite_channel() {
        let mut s = Settings { preamp: -300, ..Settings::default() };
        assert_eq!(s.channel_gains(), (-300, -300));
        s.balance = -600;
        assert_eq!(s.channel_gains(), (-300, -900));
        s.balance = 600;
        assert_eq!(s.channel_gains(), (-900, -300));
    }
    #[test]
    fn validates_effect_intensities() {
        assert_eq!(Settings::parse("effects=1,2,3,4,5").unwrap().effects, [1,2,3,4,5]);
        assert!(Settings::parse("effects=0,0,0,0,11").is_err());
        assert!(Settings::parse("effects=1,2").is_err());
    }
    #[test]
    fn dynamic_boost_respects_gain_limits_and_eq_headroom() {
        let mut s = Settings::default();
        s.effects[3] = 3;
        assert_eq!(s.channel_gains(), (470, 470));
        s.bands[0] = 300;
        assert_eq!(s.channel_gains(), (170, 170));
        s.effects[3] = 10;
        assert_eq!(s.channel_gains(), (860, 860));
        s.bands = [0; 31];
        for (level, expected) in [0, 160, 310, 470, 660, 1000, 1160, 1160, 1160, 1160, 1160].into_iter().enumerate() {
            s.effects[3] = level as u8;
            assert_eq!(s.channel_gains(), (expected, expected));
        }
    }
}
