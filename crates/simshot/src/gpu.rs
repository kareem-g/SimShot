//! Which Vulkan driver draws the phone's Metal: an NVIDIA GPU when there is one, else Mesa's CPU driver
//! (lavapipe). The switch is `simshot up --gpu` / `SIMSHOT_GPU` (auto, nvidia, cpu); `scripts/phone.sh` makes
//! the same choice in shell when it boots the phone, and this module reports it for `doctor` and `status`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The rendering backend a boot uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The NVIDIA GPU when there is one, else lavapipe.
    Auto,
    /// The NVIDIA GPU; the phone does not start without one.
    Nvidia,
    /// Lavapipe (CPU) even when a GPU is there.
    Cpu,
}

/// Parses a `SIMSHOT_GPU` / `--gpu` value (`off` is the old name for `cpu`).
pub fn parse_mode(s: &str) -> Result<Mode, String> {
    match s {
        "auto" => Ok(Mode::Auto),
        "nvidia" => Ok(Mode::Nvidia),
        "cpu" | "off" => Ok(Mode::Cpu),
        other => Err(format!(
            "SIMSHOT_GPU must be auto, nvidia or cpu (got {other:?})"
        )),
    }
}

/// The mode from the environment, or `auto` when it is not set.
pub fn mode_from_env() -> Result<Mode, String> {
    match std::env::var("SIMSHOT_GPU") {
        Ok(v) => parse_mode(&v),
        Err(_) => Ok(Mode::Auto),
    }
}

/// Vulkan ICD files in the usual directories, by file name.
fn icd_files() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for d in ["/etc/vulkan/icd.d", "/usr/share/vulkan/icd.d"] {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "json") {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn file_name_contains(p: &Path, needle: &str) -> bool {
    p.file_name()
        .is_some_and(|n| n.to_string_lossy().contains(needle))
}

/// Whether `vulkaninfo` reports an NVIDIA driver behind this ICD, or, without it, the NVIDIA kernel driver has a
/// GPU loaded. Same check as `scripts/phone.sh`'s `nvidia_icd`.
fn nvidia_drives(icd: &Path) -> bool {
    if let Ok(o) = Command::new("vulkaninfo")
        .arg("--summary")
        .env("VK_ICD_FILENAMES", icd)
        .output()
    {
        let text = String::from_utf8_lossy(&o.stdout);
        return text.lines().any(|l| {
            let t = l.trim_start();
            t.starts_with("driverName")
                && t.split('=').nth(1).is_some_and(|v| v.trim() == "NVIDIA")
        });
    }
    std::fs::read_dir("/proc/driver/nvidia/gpus")
        .is_ok_and(|mut rd| rd.next().is_some())
}

/// The NVIDIA driver's ICD file when it drives a GPU here (any model).
pub fn nvidia_icd() -> Option<PathBuf> {
    icd_files()
        .into_iter()
        .filter(|p| file_name_contains(p, "nvidia_icd"))
        .find(|p| nvidia_drives(p))
}

/// This machine's NVIDIA GPU model, for the report (best effort).
pub fn nvidia_name() -> Option<String> {
    let out = Command::new("nvidia-smi")
        .args(["--query-gpu=name", "--format=csv,noheader"])
        .output()
        .ok()?;
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// Mesa's CPU Vulkan driver (lavapipe), when installed.
pub fn lavapipe_icd() -> Option<PathBuf> {
    icd_files()
        .into_iter()
        .find(|p| file_name_contains(p, "lvp_icd"))
}

/// What an ICD file draws on, from its name.
pub fn describe_icd(path: &Path) -> &'static str {
    if file_name_contains(path, "nvidia_icd") {
        "NVIDIA GPU"
    } else if file_name_contains(path, "lvp_icd") {
        "lavapipe (CPU)"
    } else {
        "a Vulkan driver"
    }
}

/// What a boot with this mode renders on.
pub struct Resolved {
    /// The ICD file the boot passes, if the choice names one.
    pub icd: Option<PathBuf>,
    /// One line for `doctor`, e.g. `auto: NVIDIA GPU (GeForce GTX 1650 Ti)`.
    pub describe: String,
}

/// The pure core of the choice, so tests can feed it found (or missing) drivers. Mirrors `metal_icd` in
/// `scripts/phone.sh`: an explicit `VK_ICD_FILENAMES` wins, then the mode, then lavapipe.
pub fn resolve_with(
    mode: Mode,
    nvidia: Option<&Path>,
    lavapipe: Option<&Path>,
    explicit: Option<&str>,
) -> Result<Resolved, String> {
    if let Some(list) = explicit {
        if let Some(first) = list.split(':').find(|p| !p.is_empty()) {
            let p = PathBuf::from(first);
            return Ok(Resolved {
                icd: Some(p.clone()),
                describe: format!(
                    "VK_ICD_FILENAMES overrides SIMSHOT_GPU: {} ({})",
                    p.display(),
                    describe_icd(&p)
                ),
            });
        }
    }
    let mode_name = match mode {
        Mode::Auto => "auto",
        Mode::Nvidia => "nvidia",
        Mode::Cpu => "cpu",
    };
    match mode {
        Mode::Auto | Mode::Nvidia => {
            if let Some(icd) = nvidia {
                let name = nvidia_name().map(|n| format!(" ({n})")).unwrap_or_default();
                return Ok(Resolved {
                    icd: Some(icd.to_path_buf()),
                    describe: format!("{mode_name}: NVIDIA GPU{name}"),
                });
            }
            if mode == Mode::Nvidia {
                return Err(
                    "SIMSHOT_GPU=nvidia but NVIDIA's driver has no GPU here".to_string(),
                );
            }
        }
        Mode::Cpu => {}
    }
    if let Some(icd) = lavapipe {
        return Ok(Resolved {
            icd: Some(icd.to_path_buf()),
            describe: format!("{mode_name}: lavapipe (CPU)"),
        });
    }
    match mode {
        Mode::Cpu => Err(
            "SIMSHOT_GPU=cpu but lavapipe is not installed (mesa-vulkan-drivers)".to_string(),
        ),
        Mode::Auto => Ok(Resolved {
            icd: None,
            describe: "auto: no GPU or lavapipe here; the Vulkan loader picks".to_string(),
        }),
        Mode::Nvidia => unreachable!(),
    }
}

/// The backend a boot with this mode renders on, from what is installed on this machine.
pub fn resolve(mode: Mode) -> Result<Resolved, String> {
    let nvidia = nvidia_icd();
    let lavapipe = lavapipe_icd();
    let explicit = std::env::var("VK_ICD_FILENAMES").ok();
    resolve_with(
        mode,
        nvidia.as_deref(),
        lavapipe.as_deref(),
        explicit.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_parse_and_reject() {
        assert_eq!(parse_mode("auto"), Ok(Mode::Auto));
        assert_eq!(parse_mode("nvidia"), Ok(Mode::Nvidia));
        assert_eq!(parse_mode("cpu"), Ok(Mode::Cpu));
        assert_eq!(parse_mode("off"), Ok(Mode::Cpu));
        assert!(parse_mode("gpu").is_err());
        assert!(parse_mode("").is_err());
    }

    #[test]
    fn icds_are_described_by_name() {
        assert_eq!(
            describe_icd(Path::new("/usr/share/vulkan/icd.d/nvidia_icd.json")),
            "NVIDIA GPU"
        );
        assert_eq!(
            describe_icd(Path::new("/usr/share/vulkan/icd.d/lvp_icd.json")),
            "lavapipe (CPU)"
        );
        assert_eq!(
            describe_icd(Path::new("/usr/share/vulkan/icd.d/intel_icd.json")),
            "a Vulkan driver"
        );
    }

    #[test]
    fn resolve_prefers_the_gpu_then_lavapipe() {
        let gpu = Path::new("/usr/share/vulkan/icd.d/nvidia_icd.json");
        let cpu = Path::new("/usr/share/vulkan/icd.d/lvp_icd.json");
        let r = resolve_with(Mode::Auto, Some(gpu), Some(cpu), None).unwrap();
        assert_eq!(r.icd.as_deref(), Some(gpu));
        assert!(r.describe.contains("NVIDIA GPU"), "{}", r.describe);
        let r = resolve_with(Mode::Auto, None, Some(cpu), None).unwrap();
        assert_eq!(r.icd.as_deref(), Some(cpu));
        assert!(r.describe.contains("lavapipe"), "{}", r.describe);
        let r = resolve_with(Mode::Cpu, Some(gpu), Some(cpu), None).unwrap();
        assert_eq!(r.icd.as_deref(), Some(cpu));
        assert!(resolve_with(Mode::Nvidia, None, Some(cpu), None).is_err());
        assert!(resolve_with(Mode::Cpu, Some(gpu), None, None).is_err());
        let r = resolve_with(Mode::Auto, None, None, None).unwrap();
        assert_eq!(r.icd, None);
    }

    #[test]
    fn resolve_lets_an_explicit_icd_win() {
        let gpu = Path::new("/usr/share/vulkan/icd.d/nvidia_icd.json");
        let cpu = Path::new("/usr/share/vulkan/icd.d/lvp_icd.json");
        let r = resolve_with(
            Mode::Cpu,
            Some(gpu),
            Some(cpu),
            Some("/usr/share/vulkan/icd.d/nvidia_icd.json"),
        )
        .unwrap();
        assert_eq!(r.icd.as_deref(), Some(gpu));
        assert!(r.describe.contains("overrides"), "{}", r.describe);
    }
}
