use ksni::menu::{CheckmarkItem, StandardItem};

use crate::autostart;
use crate::icon;
use crate::sensor::ThermalReading;

pub struct ThermalTray {
    pub reading: ThermalReading,
    pub peak: f32,
    pub device: String,
    pub autostart: bool,
}

impl ksni::Tray for ThermalTray {
    fn id(&self) -> String {
        "nvme-thermal".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![icon::temp_icon(&self.reading)]
    }

    fn title(&self) -> String {
        format!("NVMe {}", self.device)
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: format!("NVMe {}: {:.1}°C", self.device, self.reading.temp_c),
            description: format!(
                "warn {:.0}°C / crit {:.0}°C · peak {:.1}°C",
                self.reading.warn_c, self.reading.crit_c, self.peak
            ),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: format!("Now: {:.1}°C", self.reading.temp_c),
                enabled: false,
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: format!("Peak: {:.1}°C", self.peak),
                enabled: false,
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: format!("Warning at: {:.0}°C", self.reading.warn_c),
                enabled: false,
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: format!("Critical at: {:.0}°C", self.reading.crit_c),
                enabled: false,
                ..Default::default()
            }
            .into(),
            ksni::MenuItem::Separator,
            StandardItem {
                label: "Reset peak".into(),
                activate: Box::new(|tray: &mut Self| {
                    tray.peak = tray.reading.temp_c;
                }),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: "Autostart".into(),
                checked: autostart::is_enabled(),
                activate: Box::new(|tray: &mut Self| {
                    autostart::toggle();
                    tray.autostart = autostart::is_enabled();
                }),
                ..Default::default()
            }
            .into(),
            ksni::MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}
