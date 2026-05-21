use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalReading {
    pub temp_c: f32,
    pub warn_c: f32,
    pub crit_c: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalLevel {
    Ok,
    Warm,
    Hot,
    Critical,
}

impl ThermalReading {
    pub fn level(&self) -> ThermalLevel {
        if self.temp_c >= self.crit_c {
            ThermalLevel::Critical
        } else if self.temp_c >= self.warn_c {
            ThermalLevel::Hot
        } else if self.temp_c >= self.warn_c - 15.0 {
            ThermalLevel::Warm
        } else {
            ThermalLevel::Ok
        }
    }
}

/// Find the hwmon directory backing a specific nvme controller (e.g. "nvme0").
///
/// The kernel exposes one hwmon per NVMe controller, all named "nvme". We
/// resolve each candidate's `device` symlink and match by the controller name
/// so we stay pinned to the built-in disk even when other NVMe drives appear
/// (e.g. a 2TB drive in a USB enclosure).
pub fn find_hwmon(device: &str) -> Result<PathBuf> {
    let base = Path::new("/sys/class/hwmon");
    let mut candidates: Vec<String> = Vec::new();

    for entry in fs::read_dir(base).with_context(|| format!("reading {}", base.display()))? {
        let entry = entry?;
        let path = entry.path();

        let name = fs::read_to_string(path.join("name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if name != "nvme" {
            continue;
        }

        let dev_path = match fs::canonicalize(path.join("device")) {
            Ok(p) => p,
            Err(_) => continue,
        };
        let dev_name = dev_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        candidates.push(dev_name.clone());

        if dev_name == device {
            return Ok(path);
        }
    }

    bail!("no hwmon entry found for device {device:?}; available nvme controllers: {candidates:?}")
}

fn read_milli(p: &Path) -> Result<f32> {
    let s = fs::read_to_string(p).with_context(|| format!("reading {}", p.display()))?;
    let v: i64 = s
        .trim()
        .parse()
        .with_context(|| format!("parsing {}", p.display()))?;
    Ok(v as f32 / 1000.0)
}

pub fn read(hwmon: &Path) -> Result<ThermalReading> {
    Ok(ThermalReading {
        temp_c: read_milli(&hwmon.join("temp1_input"))?,
        warn_c: read_milli(&hwmon.join("temp1_max"))?,
        crit_c: read_milli(&hwmon.join("temp1_crit"))?,
    })
}
