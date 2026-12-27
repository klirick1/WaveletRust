//! Parse active AudioFlinger tracks against the session owner table.
use std::collections::HashSet;

/// Find active tracks belonging to application packages across media players.
pub fn active_media_sessions(dump: &str) -> Vec<u32> {
    let mut packages = HashSet::new();
    let mut in_refs = false;
    for line in dump.lines() {
        if line.trim() == "Global session refs:" {
            in_refs = true;
            continue;
        }
        if !in_refs { continue; }
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() == 5 && fields[0].parse::<u32>().is_ok() {
            let package = fields[4];
            if package.contains('.') && !package.starts_with("android.")
                && !package.starts_with("com.android.") && !package.starts_with("com.google.android.gms") {
                packages.insert(package);
            }
        }
    }
    let mut sessions: Vec<_> = packages.into_iter()
        .flat_map(|package| active_sessions(dump, package)).collect();
    sessions.sort_unstable();
    sessions.dedup();
    sessions
}

pub fn active_sessions(dump: &str, package: &str) -> Vec<u32> {
    let mut owned = HashSet::new();
    let mut in_refs = false;
    for line in dump.lines() {
        if line.trim() == "Global session refs:" {
            in_refs = true;
            continue;
        }
        if !in_refs { continue; }
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() == 5 && fields[4] == package {
            if let Ok(id) = fields[0].parse::<u32>() {
                if id != 0 { owned.insert(id); }
            }
        }
    }
    let mut active = HashSet::new();
    let mut tracks = false;
    for line in dump.lines() {
        if line.contains("Tracks of which") || line.trim().ends_with(" Tracks") {
            tracks = true;
            continue;
        }
        if line.contains("Effect Chains") || line.contains("Local log:") {
            tracks = false;
        }
        if !tracks { continue; }
        let f: Vec<_> = line.split_whitespace().collect();
        // Type is blank for normal tracks in this ROM's dump.
        if f.len() >= 7 && f[0].parse::<u32>().is_ok() && f[1] == "yes" && f[5] == "A" {
            if let Ok(id) = f[3].parse::<u32>() {
                if owned.contains(&id) { active.insert(id); }
            }
        }
    }
    let mut result: Vec<_> = active.into_iter().collect();
    result.sort_unstable();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selects_only_owned_active_tracks() {
        let dump = "Global session refs:\n  3825 1 4424 10185 com.spotify.music\n  3881 1 4424 10185 com.spotify.music\n  9999 1 10 100 other\nHardware status: 0\n4 Tracks of which 2 are active\n Type Id Active Client Session Port Id S\n 536 yes 4424 3825 527 A";
        let dump = format!("{dump} 0\n537 no 4424 3881 528 I 0\n538 yes 10 9999 529 A 0\n0 Effect Chains\n");
        assert_eq!(active_sessions(&dump, "com.spotify.music"), vec![3825]);
        assert!(active_sessions(&dump, "missing").is_empty());
        assert_eq!(active_media_sessions(&dump), vec![3825]);
    }
}
