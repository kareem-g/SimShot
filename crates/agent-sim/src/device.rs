//! Where an x86Sim phone keeps its frame ring and input socket.

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

/// One x86Sim device, found by name under x86Sim's data directory.
#[derive(Debug, Clone)]
pub struct Device {
    pub dir: PathBuf,
}

/// x86Sim's data directory: `$X86SIM_DATA`, else `$XDG_DATA_HOME/x86sim`, else `~/.local/share/x86sim`.
pub fn data_dir() -> Result<PathBuf> {
    if let Some(d) = std::env::var_os("X86SIM_DATA") {
        return Ok(PathBuf::from(d));
    }
    if let Some(d) = std::env::var_os("XDG_DATA_HOME") {
        return Ok(PathBuf::from(d).join("x86sim"));
    }
    let home = std::env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".local/share/x86sim"))
}

/// x86Sim's cache directory (Darling prefixes, logs): `$X86SIM_CACHE`, else `$XDG_CACHE_HOME/x86sim`, else
/// `~/.cache/x86sim`, as x86Sim's AppRun picks it.
pub fn cache_dir() -> Result<PathBuf> {
    if let Some(d) = std::env::var_os("X86SIM_CACHE") {
        return Ok(PathBuf::from(d));
    }
    if let Some(d) = std::env::var_os("XDG_CACHE_HOME") {
        return Ok(PathBuf::from(d).join("x86sim"));
    }
    let home = std::env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".cache/x86sim"))
}

impl Device {
    /// `name` is a device name (`a` for `var/device-a64-a`, empty for x86Sim's default `var/device-a64`) or a path
    /// to a device directory.
    pub fn find(name: &str) -> Result<Self> {
        let given = Path::new(name);
        let dir = if given.is_absolute() || name.contains('/') {
            given.to_path_buf()
        } else {
            let var = data_dir()?.join("var");
            if name.is_empty() {
                var.join("device-a64")
            } else {
                var.join(format!("device-a64-{name}"))
            }
        };
        if !dir.join("sim.env").is_file() {
            bail!(
                "no x86Sim device at {} (create one with `x86sim device create`)",
                dir.display()
            );
        }
        Ok(Self { dir })
    }

    /// One value from the device's sim.env (`KEY=value` lines).
    fn env_value(&self, key: &str) -> Result<String> {
        let text = std::fs::read_to_string(self.dir.join("sim.env"))
            .with_context(|| format!("reading {}/sim.env", self.dir.display()))?;
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .map(str::to_string)
            .with_context(|| format!("sim.env has no {key}"))
    }

    /// A guest path in sim.env as the host sees it (without Darling's `/Volumes/SystemRoot` prefix).
    fn host_path(value: &str) -> &str {
        value.strip_prefix("/Volumes/SystemRoot").unwrap_or(value)
    }

    /// The frame ring simfb writes, as the host sees it (sim.env's SIMFB_RING without Darling's
    /// `/Volumes/SystemRoot` prefix).
    pub fn ring_path(&self) -> Result<PathBuf> {
        Ok(PathBuf::from(Self::host_path(&self.env_value("SIMFB_RING")?)))
    }

    /// The frame ring for display `display` (1 is the outer/main display; 2 is a foldable's inner
    /// display): simfb names an extra display's ring after its screenID, not its index — the
    /// Duo's inner display is screenID 3, so its ring is `<base>-3.ring`, not `<base>-2.ring`.
    /// Display N is therefore the (N-1)th extra ring next to the base ring, in screenID order;
    /// with no extra ring the literal `<base>-N.ring` name is returned, so the caller still
    /// reports that display as having no frame.
    pub fn ring_path_for(&self, display: u32) -> Result<PathBuf> {
        let base = self.ring_path()?;
        if display <= 1 {
            return Ok(base);
        }
        if let (Some(parent), Some(stem)) = (base.parent(), base.file_stem()) {
            let stem = stem.to_string_lossy().into_owned();
            let prefix = format!("{stem}-");
            let mut extra: Vec<u32> = std::fs::read_dir(parent)
                .into_iter()
                .flatten()
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .strip_prefix(&prefix)
                        .and_then(|rest| rest.strip_suffix(".ring"))
                        .and_then(|n| n.parse::<u32>().ok())
                })
                .collect();
            extra.sort_unstable();
            if let Some(n) = extra.get((display - 2) as usize) {
                return Ok(parent.join(format!("{stem}-{n}.ring")));
            }
        }
        let s = base.to_string_lossy();
        let stem = s.strip_suffix(".ring").unwrap_or(&s);
        Ok(PathBuf::from(format!("{stem}-{display}.ring")))
    }

    /// The hinge file the engine writes (`<shared-resources>/hinge`, degrees with one decimal):
    /// the foldable's hinge angle as the host sees it.
    pub fn hinge_path(&self) -> Result<PathBuf> {
        let dir = self.env_value("SIMULATOR_SHARED_RESOURCES_DIRECTORY")?;
        Ok(PathBuf::from(Self::host_path(&dir)).join("hinge"))
    }

    /// simhid's input socket (a symlink when the device path is too long for a Unix socket).
    pub fn hid_socket(&self) -> PathBuf {
        let link = self.dir.join("data/simhid.sock");
        std::fs::canonicalize(&link).unwrap_or(link)
    }

    /// The file scripts/phone.sh's watchdog keeps while it brings the phone's backboardd back.
    pub fn healing_marker(&self) -> PathBuf {
        self.dir.join(".agent-sim-healing")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_device(name: &str) -> (PathBuf, Device) {
        let d = std::env::temp_dir().join(format!(
            "agent-sim-device-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let ring = d.join("x86sim-a64-duo-simfb.ring");
        std::fs::write(
            d.join("sim.env"),
            format!(
                "SIMFB_RING=/Volumes/SystemRoot{}\nSIMULATOR_SHARED_RESOURCES_DIRECTORY=/Volumes/SystemRoot/home/k/.local/share/x86sim/var/device-a64-duo/data\nSIMULATOR_DEVICE_NAME=duo\n",
                ring.display()
            ),
        )
        .unwrap();
        let dev = Device { dir: d.clone() };
        (d, dev)
    }

    #[test]
    fn ring_paths_follow_simfb_naming() {
        let (d, dev) = scratch_device("rings");
        assert_eq!(
            dev.ring_path().unwrap(),
            d.join("x86sim-a64-duo-simfb.ring")
        );
        assert_eq!(dev.ring_path_for(1).unwrap(), dev.ring_path().unwrap());
        // simfb names extra rings after their screenID, not their index: the Duo's inner
        // display is screenID 3, so display 2 is the first extra ring (-3), display 3 the
        // next (-5); with no more extra rings the literal name is the fallback.
        std::fs::write(d.join("x86sim-a64-duo-simfb-3.ring"), b"").unwrap();
        std::fs::write(d.join("x86sim-a64-duo-simfb-5.ring"), b"").unwrap();
        assert_eq!(
            dev.ring_path_for(2).unwrap(),
            d.join("x86sim-a64-duo-simfb-3.ring")
        );
        assert_eq!(
            dev.ring_path_for(3).unwrap(),
            d.join("x86sim-a64-duo-simfb-5.ring")
        );
        assert_eq!(
            dev.ring_path_for(4).unwrap(),
            d.join("x86sim-a64-duo-simfb-4.ring")
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn hinge_path_is_the_shared_resources_file() {
        let (d, dev) = scratch_device("hinge");
        assert_eq!(
            dev.hinge_path().unwrap(),
            PathBuf::from("/home/k/.local/share/x86sim/var/device-a64-duo/data/hinge")
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
