mod autostart;
mod icon;
mod notify;
mod sensor;
mod tray;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use ksni::TrayMethods;
use tracing::{error, info, warn};

use tray::ThermalTray;

const TRAY_MAX_RETRIES: u32 = 10;
const TRAY_RETRY_DELAY: Duration = Duration::from_secs(3);

#[derive(Parser)]
#[command(name = "nvme-thermal", about = "NVMe temperature tray monitor")]
struct Cli {
    /// NVMe controller to monitor (e.g. nvme0 — the built-in disk).
    #[arg(long, default_value = "nvme0")]
    device: String,

    /// Poll interval in seconds.
    #[arg(long, default_value_t = 5)]
    interval: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    let hwmon = match sensor::find_hwmon(&cli.device) {
        Ok(p) => p,
        Err(e) => {
            error!("{e:#}");
            std::process::exit(1);
        }
    };
    info!("Monitoring {} via {}", cli.device, hwmon.display());

    let initial = sensor::read(&hwmon)?;
    info!(
        "Initial: {:.1}°C (warn {:.0}, crit {:.0})",
        initial.temp_c, initial.warn_c, initial.crit_c
    );

    let mut notifier = notify::Notifier::new();
    notifier.on_reading(&initial);

    let handle = spawn_tray_with_retry(&hwmon, &cli.device, initial).await;
    info!("Tray spawned");

    let interval = Duration::from_secs(cli.interval.max(1));
    let mut ticker = tokio::time::interval(interval);
    ticker.tick().await; // discard first immediate tick

    loop {
        ticker.tick().await;
        match sensor::read(&hwmon) {
            Ok(reading) => {
                notifier.on_reading(&reading);
                handle
                    .update(move |tray| {
                        tray.reading = reading;
                        if reading.temp_c > tray.peak {
                            tray.peak = reading.temp_c;
                        }
                    })
                    .await;
            }
            Err(e) => warn!("sensor read failed: {e:#}"),
        }
    }
}

fn build_tray(device: &str, reading: sensor::ThermalReading) -> ThermalTray {
    ThermalTray {
        reading,
        peak: reading.temp_c,
        device: device.to_string(),
        autostart: autostart::is_enabled(),
    }
}

async fn spawn_tray_with_retry(
    hwmon: &PathBuf,
    device: &str,
    initial: sensor::ThermalReading,
) -> ksni::Handle<ThermalTray> {
    let tray = build_tray(device, initial);
    match tray.spawn().await {
        Ok(h) => return h,
        Err(e) => warn!(
            "Failed to spawn tray: {e}. Retrying every {}s (SNI watcher may not be ready)…",
            TRAY_RETRY_DELAY.as_secs()
        ),
    }

    for attempt in 1..=TRAY_MAX_RETRIES {
        tokio::time::sleep(TRAY_RETRY_DELAY).await;
        info!("Retry {attempt}/{TRAY_MAX_RETRIES}…");

        let reading = sensor::read(hwmon).unwrap_or(initial);
        let tray = build_tray(device, reading);
        match tray.spawn().await {
            Ok(h) => return h,
            Err(e) => warn!("Attempt {attempt} failed: {e}"),
        }
    }

    error!(
        "Could not connect to StatusNotifierWatcher after {} attempts. \
         Is an AppIndicator/KStatusNotifierItem host running?",
        TRAY_MAX_RETRIES
    );
    std::process::exit(1);
}
