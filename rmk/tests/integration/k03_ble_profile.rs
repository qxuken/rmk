use embassy_futures::select::select;
use rmk::event::{ConnectionStatus, ConnectionStatusChangeEvent, ConnectionType, publish_event};
use rmk::k;
use rmk::processor::builtin::profile_layers;
use rmk::test_support::test_block_on;
use rmk::types::action::{Action, KeyAction};
use rmk::types::ble::BleState;
use rmk::types::connection::UsbState;
use rmk::types::constants::NUM_BLE_PROFILE;
use rmk::types::keycode::HidKeyCode;

use crate::simulator::SimKeyboard;

fn layout() -> [[[KeyAction; 6]; 10]; 8] {
    let mut layers = [[[KeyAction::Transparent; 6]; 10]; 8];
    layers[0][4][0] = k!(LGui);
    layers[0][4][2] = k!(LCtrl);
    layers[0][4][3] = k!(LAlt);
    layers[0][4][4] = KeyAction::Single(Action::LayerOn(6));
    layers[0][9][2] = KeyAction::Single(Action::LayerOn(7));
    layers[0][9][5] = KeyAction::Single(Action::LayerToggle(1));
    layers[1][4][0] = k!(LAlt);
    layers[1][4][2] = k!(LGui);
    layers[1][4][3] = k!(LCtrl);
    layers[6][0][4] = k!(F1);
    layers[7][7][0] = k!(Left);
    for slot in 0..NUM_BLE_PROFILE.min(5) {
        layers[6][1][4 - slot] = KeyAction::Single(Action::User(slot as u8));
    }
    layers
}

fn connected(profile: u8) -> ConnectionStatus {
    let mut status = ConnectionStatus::new();
    status.ble.profile = profile;
    status.ble.state = BleState::Connected;
    status
}

fn route(keyboard: &mut SimKeyboard, status: ConnectionStatus) -> &mut SimKeyboard {
    keyboard
        .publish(async move { publish_event(ConnectionStatusChangeEvent(status)) })
        .delay(1)
}

fn overlays() -> [u8; NUM_BLE_PROFILE] {
    core::array::from_fn(|slot| (slot + 1) as u8)
}

async fn run(keyboard: &mut SimKeyboard) {
    select(profile_layers::run(keyboard.keymap, &overlays()), keyboard.run()).await;
}

#[test]
fn unassigned_profile_does_not_activate_a_layer() {
    test_block_on(async {
        let keyboard = SimKeyboard::builder(layout()).build().await;
        rmk::test_support::seed_connection_status(connected(NUM_BLE_PROFILE as u8));
        assert!(embassy_futures::poll_once(profile_layers::run(keyboard.keymap, &overlays())).is_pending());
        assert_eq!(keyboard.keymap.active_layer(), 0);
    });
}

#[test]
fn startup_reads_an_already_connected_profile_without_waiting_for_an_event() {
    test_block_on(async {
        let keyboard = SimKeyboard::builder(layout()).build().await;
        rmk::test_support::seed_connection_status(connected(1));
        assert!(embassy_futures::poll_once(profile_layers::run(keyboard.keymap, &overlays())).is_pending());
        assert_eq!(keyboard.keymap.active_layer(), 2);
    });
}

#[test]
fn knob_layout_keeps_typing_and_right_modifiers_when_slot_zero_uses_mac() {
    test_block_on(async {
        let mut keys = layout();
        keys[0][2][4] = k!(A);
        keys[0][4][1] = k!(Space);
        keys[0][9] = [
            k!(AudioMute),
            k!(Enter),
            KeyAction::Single(Action::LayerOn(7)),
            k!(LAlt),
            k!(RCtrl),
            k!(RGui),
        ];
        let mut keyboard = SimKeyboard::builder(keys).build().await;
        route(&mut keyboard, connected(0))
            .tap(4, 2, 10)
            .expect_keys_with_mods(8, [])
            .expect_keys([])
            .tap(2, 4, 10)
            .expect_keys([HidKeyCode::A])
            .expect_keys([])
            .tap(4, 1, 10)
            .expect_keys([HidKeyCode::Space])
            .expect_keys([]);
        for (col, mask) in [(3, 4), (4, 16), (5, 128)] {
            keyboard.tap(9, col, 10).expect_keys_with_mods(mask, []).expect_keys([]);
        }
        route(&mut keyboard, connected(1))
            .tap(4, 2, 10)
            .expect_keys_with_mods(1, [])
            .expect_keys([]);
        run(&mut keyboard).await;
    });
}

#[test]
fn first_connection_to_slot_zero_sends_command_beside_space() {
    test_block_on(async {
        let mut keyboard = SimKeyboard::builder(layout()).build().await;
        route(&mut keyboard, connected(0))
            .tap(4, 2, 10)
            .expect_keys_with_mods(8, [])
            .expect_keys([]);
        run(&mut keyboard).await;
    });
}

#[test]
fn restored_windows_slot_and_all_profile_keys_use_their_own_overlay() {
    test_block_on(async {
        let mut keys = layout();
        // Give each overlay a distinct key so the test can tell which one is active.
        for (n, key) in [k!(A), k!(B), k!(C), k!(D), k!(E)].into_iter().enumerate() {
            keys[n + 1][2][4] = key;
        }
        let mut keyboard = SimKeyboard::builder(keys).build().await;
        keyboard.with_ergohaven_user_keys();
        route(&mut keyboard, connected(1))
            .tap(2, 4, 10)
            .expect_keys([HidKeyCode::B])
            .expect_keys([]);
        for (slot, key) in [
            HidKeyCode::A,
            HidKeyCode::B,
            HidKeyCode::C,
            HidKeyCode::D,
            HidKeyCode::E,
        ]
        .into_iter()
        .take(NUM_BLE_PROFILE)
        .enumerate()
        {
            keyboard.press(4, 4).tap(1, 4 - slot as u8, 20);
            route(&mut keyboard, connected(slot as u8))
                .tap(0, 4, 10)
                .expect_keys([HidKeyCode::F1])
                .expect_keys([])
                .press(9, 2)
                .tap(7, 0, 10)
                .expect_keys([HidKeyCode::Left])
                .expect_keys([])
                .tap(0, 4, 10)
                .expect_keys([HidKeyCode::F1])
                .expect_keys([])
                .release(4, 4)
                .release(9, 2)
                .tap(2, 4, 10)
                .expect_keys([key])
                .expect_keys([]);
            let modifiers = if slot == 0 { [4, 8, 1] } else { [8, 1, 4] };
            for (col, mask) in [0, 2, 3].into_iter().zip(modifiers) {
                keyboard.tap(4, col, 10).expect_keys_with_mods(mask, []).expect_keys([]);
            }
        }
        run(&mut keyboard).await;
        let switches = ["Switch(0)", "Switch(1)", "Switch(2)", "Switch(3)", "Switch(4)"];
        assert_eq!(keyboard.ble_profile_actions(), &switches[..NUM_BLE_PROFILE.min(5)]);
    });
}

#[test]
fn holding_fn_w_clears_only_profile_one_with_usb_attached() {
    test_block_on(async {
        let mut keyboard = SimKeyboard::builder(layout()).build().await;
        keyboard.with_ergohaven_user_keys();
        let mut status = connected(1);
        status.ble.bonded = true;
        status.usb = UsbState::Configured;
        status.preferred = ConnectionType::Ble;

        route(&mut keyboard, status)
            .press(4, 4) // Left Fn
            .delay(50)
            .press(1, 3) // W on the profile layer
            .delay(5100)
            .release(1, 3)
            .release(4, 4);
        run(&mut keyboard).await;

        assert_eq!(
            keyboard.ble_profile_actions(),
            ["ClearSlot(1)", "Switch(1)", "Switch(1)"]
        );
    });
}

#[test]
fn thumb_override_survives_sleep_and_reselect_until_a_different_profile_connects() {
    test_block_on(async {
        let mut keyboard = SimKeyboard::builder(layout()).build().await;
        route(&mut keyboard, connected(1)).tap(9, 5, 10);
        route(&mut keyboard, connected(1));
        let mut sleeping = connected(1);
        sleeping.ble.state = BleState::Sleeping;
        route(&mut keyboard, sleeping);
        route(&mut keyboard, connected(1))
            .tap(4, 2, 10)
            .expect_keys_with_mods(8, [])
            .expect_keys([]);
        route(&mut keyboard, connected(2))
            .tap(4, 2, 10)
            .expect_keys_with_mods(1, [])
            .expect_keys([]);
        route(&mut keyboard, connected(0))
            .tap(9, 5, 10)
            .tap(4, 2, 10)
            .expect_keys_with_mods(1, [])
            .expect_keys([]);
        run(&mut keyboard).await;
    });
}

#[test]
fn wired_output_uses_windows_and_ignores_background_bluetooth() {
    test_block_on(async {
        let mut keyboard = SimKeyboard::builder(layout()).build().await;
        let mut both = connected(0);
        both.usb = UsbState::Configured;
        route(&mut keyboard, both)
            .tap(4, 2, 10)
            .expect_keys_with_mods(1, [])
            .expect_keys([]);
        both.preferred = ConnectionType::Ble;
        route(&mut keyboard, both).press(4, 2).expect_keys_with_mods(8, []);
        both.preferred = ConnectionType::Usb;
        route(&mut keyboard, both)
            .release(4, 2)
            .expect_keys([])
            .tap(4, 2, 10)
            .expect_keys_with_mods(1, [])
            .expect_keys([]);
        run(&mut keyboard).await;
    });
}

#[test]
fn custom_mapping_selects_an_overlay_or_the_base_without_special_key_bindings() {
    test_block_on(async {
        let mut keys = [[[KeyAction::Transparent; 6]; 10]; 8];
        keys[0][0][0] = k!(A);
        keys[3][0][0] = k!(B);
        let mut mapping = [0; NUM_BLE_PROFILE];
        mapping[0] = 3;
        let mut keyboard = SimKeyboard::builder(keys).build().await;
        route(&mut keyboard, connected(0))
            .tap(0, 0, 10)
            .expect_keys([HidKeyCode::B])
            .expect_keys([]);
        route(&mut keyboard, connected(1))
            .tap(0, 0, 10)
            .expect_keys([HidKeyCode::A])
            .expect_keys([]);
        select(profile_layers::run(keyboard.keymap, &mapping), keyboard.run()).await;
    });
}
