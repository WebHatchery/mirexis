//! Relay Mast station label for the risky intelligence pulse.

use crate::campaign::{RELAY_SCAN_POWER_COST, RELAY_SIGNAL_ATTENTION};

pub fn relay_button_label(
    campaign_complete: bool,
    already_scanned: bool,
    power: i32,
    factions_available: bool,
) -> String {
    if campaign_complete {
        "RELAY // ROUTE CLOSED".to_owned()
    } else if already_scanned {
        "RELAY // SCANNED".to_owned()
    } else if power < RELAY_SCAN_POWER_COST {
        format!("RELAY // NEED {} PWR", RELAY_SCAN_POWER_COST)
    } else if !factions_available {
        "RELAY // NO SIGNAL".to_owned()
    } else {
        format!(
            "RELAY // {} PWR +{} ATT",
            RELAY_SCAN_POWER_COST, RELAY_SIGNAL_ATTENTION
        )
    }
}
