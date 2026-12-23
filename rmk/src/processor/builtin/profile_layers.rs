//! Select a keymap overlay when the active host changes.

use crate::NUM_BLE_PROFILE;
use crate::event::{ConnectionStatusChangeEvent, ConnectionType, EventSubscriber, SubscribableEvent};
use crate::keymap::KeyMap;

/// Run the optional `[ble].profile_layers` mapping in host profile order.
/// Layer zero requests the base keymap without an overlay.
pub async fn run(keymap: &KeyMap<'_>, layers: &[u8; NUM_BLE_PROFILE]) -> ! {
    let mut changes = ConnectionStatusChangeEvent::subscriber();
    let mut status = crate::state::current_connection_status();
    let mut previous = None;
    loop {
        let profile = match status.decide_active() {
            Some(ConnectionType::Ble) => Some(status.ble.profile),
            Some(ConnectionType::Usb) => None,
            // Retain manual layer changes across sleep and same-profile reconnects.
            None => previous,
        };
        if profile != previous {
            previous = profile;
            let selected = profile.and_then(|slot| layers.get(usize::from(slot)));
            for &layer in layers {
                if layer == 0 {
                    continue;
                }
                if selected == Some(&layer) {
                    keymap.activate_layer_if_inactive(layer);
                } else {
                    keymap.deactivate_layer_if_active(layer);
                }
            }
        }
        status = changes.next_event().await.0;
    }
}
