use rmk::core_traits::Runnable;
use rmk::event::{ConnectionStatusChangeEvent, ConnectionType, EventSubscriber, SubscribableEvent};
use rmk::k;
use rmk::keymap::KeyMap;
use rmk::types::action::{Action, KeyAction};

// Layer 0 is the shared Windows base. Fn layers 6 and 7 take precedence.
const OVERLAYS: [u8; 5] = [1, 2, 3, 4, 5];

pub struct ProfileLayers<'a>(pub &'a KeyMap<'a>);

impl Runnable for ProfileLayers<'_> {
    async fn run(&mut self) -> ! {
        let mut changes = ConnectionStatusChangeEvent::subscriber();
        let mut status = rmk::state::current_connection_status();
        let mut previous = None;
        loop {
            let overlay = match status.decide_active() {
                Some(ConnectionType::Ble) => OVERLAYS.get(status.ble.profile as usize).copied(),
                Some(ConnectionType::Usb) => None,
                // Keep the thumb override across sleep and same-slot reconnects.
                None => previous,
            };
            if overlay != previous {
                previous = overlay;
                // Identify the Windows base and Mac overlay independently of the optional thumb toggle.
                if self.0.action_at_pos(0, 4, 2) == k!(LCtrl)
                    && self.0.action_at_pos(1, 4, 2) == k!(LGui)
                    && self.0.action_at_pos(0, 4, 4) == KeyAction::Single(Action::LayerOn(6))
                    && self.0.action_at_pos(0, 9, 2) == KeyAction::Single(Action::LayerOn(7))
                {
                    for layer in OVERLAYS {
                        if Some(layer) == overlay {
                            self.0.activate_layer_if_inactive(layer);
                        } else {
                            self.0.deactivate_layer_if_active(layer);
                        }
                    }
                }
            }
            status = changes.next_event().await.0;
        }
    }
}
