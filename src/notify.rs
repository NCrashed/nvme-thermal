use std::time::{Duration, Instant};

use notify_rust::{Notification, Urgency};
use tracing::warn;

use crate::sensor::{ThermalLevel, ThermalReading};

const COOLDOWN: Duration = Duration::from_secs(60);

pub struct Notifier {
    last_level: ThermalLevel,
    last_critical_at: Option<Instant>,
}

impl Notifier {
    pub fn new() -> Self {
        Self {
            last_level: ThermalLevel::Ok,
            last_critical_at: None,
        }
    }

    pub fn on_reading(&mut self, reading: &ThermalReading) {
        let level = reading.level();

        if level == ThermalLevel::Critical && self.last_level != ThermalLevel::Critical {
            let now = Instant::now();
            let allowed = self
                .last_critical_at
                .map(|t| now.duration_since(t) > COOLDOWN)
                .unwrap_or(true);
            if allowed {
                send(
                    &format!(
                        "{:.0}°C — above critical threshold {:.0}°C",
                        reading.temp_c, reading.crit_c
                    ),
                    Urgency::Critical,
                );
                self.last_critical_at = Some(now);
            }
        }

        if self.last_level == ThermalLevel::Critical
            && matches!(level, ThermalLevel::Ok | ThermalLevel::Warm)
        {
            send(
                &format!("Cooled down to {:.0}°C", reading.temp_c),
                Urgency::Normal,
            );
        }

        self.last_level = level;
    }
}

fn send(body: &str, urgency: Urgency) {
    let res = Notification::new()
        .summary("NVMe thermal")
        .body(body)
        .icon("drive-harddisk")
        .urgency(urgency)
        .show();
    if let Err(e) = res {
        warn!("notification failed: {e}");
    }
}
