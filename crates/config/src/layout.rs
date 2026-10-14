use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelLayout {
    pub version: u32,
    pub panels: Vec<PanelState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelState {
    pub id: String,
    pub visible: bool,
    pub order: u32,
    pub width_fraction: f64,
    pub height_fraction: f64,
}

impl Default for PanelLayout {
    fn default() -> Self {
        let defaults = [
            ("connection", 0),
            ("telemetry", 1),
            ("runtime", 2),
            ("tunnels", 3),
            ("sync", 4),
            ("files", 5),
            ("logs", 6),
            ("diagnostics", 7),
            ("extensions", 8),
            ("platform", 9),
        ];
        Self {
            version: 1,
            panels: defaults
                .iter()
                .map(|(id, order)| PanelState {
                    id: id.to_string(),
                    visible: true,
                    order: *order as u32,
                    width_fraction: 1.0,
                    height_fraction: 0.25,
                })
                .collect(),
        }
    }
}
