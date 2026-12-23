# Wireless/Bluetooth

### `[ble]`

To enable BLE, add `enabled = true` under the `[ble]` section.

```toml
# Ble configuration
# To use the default configuration, ignore this section completely
[ble]
# Whether to enable BLE feature
enabled = true
# Optional layer for each Bluetooth profile, starting at profile 0.
# profile_layers = [1, 0, 0]
# Include the active profile number in the Bluetooth name.
profile_names = false
# Set the BLE tx power; higher means better signal but more power consumption. For nRF52840 the maximum tx power is 8.
# nRF52 only, ignored on other chips
default_tx_power = 0
# Host connection PHY: true = 2M (default), false = 1M.
use_2m_phy = true
# Enable or disable passkey entry, defaults to false
passkey_entry = false
# Timeout in seconds for passkey entry, defaults to 120
passkey_entry_timeout = 120
# Advertise to a BLE host, defaults to true. Setting it to false requires USB.
host_advertising = true
# nRF only: connection event length of the central, in microseconds. Unset keeps 7500.
# central_event_length_us = 3000
# nRF only: spacing of the central's connections, in microseconds. Unset keeps 7500.
# central_acl_event_spacing_us = 3750
```

### Layers by Bluetooth profile

Use `profile_layers` under `[ble]` in `keyboard.toml` to switch layers automatically
when you switch Bluetooth profiles. The first entry controls profile 0, the second
controls profile 1, and so on. A value of `0` means no extra layer.

For example, suppose you use a Mac on profile 0 and a Windows PC on profile 1.
You want the same thumb key to send Command on the Mac and Ctrl everywhere else.
With RMK's default three profiles, add one line to your existing `[ble]` section.

```toml
[ble]
enabled = true
profile_layers = [1, 0, 0]
```

Assign `LCtrl` to the thumb key on layer 0 and `LGui` (Command on macOS) to the
same key on layer 1. Leave the other keys on layer 1 transparent so they use
layer 0. Rebuild and flash the firmware after changing `keyboard.toml`.

| Active output | Layers in this example | Thumb key |
| --- | --- | --- |
| Bluetooth profile 0 (Mac) | Layer 1 over layer 0 | Command |
| Bluetooth profile 1 (Windows) | Layer 0 | Ctrl |
| Bluetooth profile 2 | Layer 0 | Ctrl |
| USB | Layer 0 | Ctrl |

RMK follows the profile number without detecting the host operating system.
The list length must match `ble_profiles_num` under `[rmk]`. Each layer number must be less than
the number of keymap layers. Profiles can share a layer. For five profiles with
independent layers, use `profile_layers = [1, 2, 3, 4, 5]`.

Reserve the listed nonzero layers for profile switching. Switching to USB clears
those layers and leaves unrelated layers, such as Fn, alone. Sleep and reconnecting
to the same profile preserve manual layer changes. Omit `profile_layers` to disable
automatic switching.

### Bluetooth profile names

Set `profile_names = true` under `[ble]` in `keyboard.toml` to show the active
slot when pairing. For example, a keyboard named `K:03` appears as `K:03 BT0`
on profile 0 and `K:03 BT2` on profile 2. The numbers match the profile keys.

This setting updates the discovery name and the Bluetooth Device Name
characteristic. It works independently of `profile_layers` and leaves the USB
name unchanged. A paired computer may still display a cached name.

The setting defaults to `false`. Boards built with the `ble_profile_names`
Cargo feature always include the slot. For existing keyboards, use the TOML
setting and keep the Cargo features unchanged to preserve storage compatibility.

### Separate Bluetooth addresses

On supported controllers, enable the RMK Cargo feature `ext_adv` to give each
host profile a stable Bluetooth address. Profile 0 keeps the keyboard's original
address. Other profiles use their own addresses for pairing and reconnection.
The split link and USB keep their original identities.

This works independently of `profile_names`. With both options enabled, a PC
paired to `K:03 BT0` can distinguish it from `K:03 BT1` during discovery.
Without `ext_adv`, all slots share an address even if their names differ.

Before changing firmware features, back up the layout, verify storage
compatibility for the board and retain a rollback image.

When migrating from a shared address, leave profile 0 paired. If a computer
on another profile can type only until you switch away, forget the old keyboard
on that computer and clear just that profile on the keyboard. An occupied
profile accepts reconnects but won't save a replacement pairing. Pair again
while the profile is empty, then switch away and back to check that the
computer reconnects automatically.

### Host advertising

`[ble].host_advertising = false` stops the keyboard from advertising to a BLE host. Use it for a split central that reaches its host over USB only, such as a dongle: the radio time goes to the split links. Profile switching still works, but no host can connect over BLE.

The build fails if `host_advertising = false` and USB is not enabled, because the keyboard would have no host link.

### Central link scheduling (nRF)

On nRF chips, the SoftDevice Controller reserves a 7.5 ms connection event for every connection of the central and spaces connections that share an interval 7.5 ms apart. A split central with two peripherals can then lose every other event of a fast link. For example, a 7.5 ms pointing link next to a 15 ms key link lands every other event on the key link.

Two keys change this before the BLE stack starts:

- `central_event_length_us`: time reserved per connection event.
- `central_acl_event_spacing_us`: time between the connections of the central. It must be at least the event length, so the central's links do not overlap.

```toml
[ble]
enabled = true
# Two 3 ms events fit in a 7.5 ms interval with 0.75 ms to spare on each side.
central_event_length_us = 3000
central_acl_event_spacing_us = 3750
```

A shorter event carries fewer packets per connection event, so keep it long enough for the traffic of the link. The settings apply to the central of a split keyboard or to a unibody keyboard, and split peripherals ignore them. Setting them on a non-nRF chip fails the build.

### Host connection PHY

`[ble].use_2m_phy` requests 2M (`true`, default) or 1M (`false`) for host connections on all supported BLE chips.

To request 1M:

```toml
[ble]
enabled = true
use_2m_phy = false
```

The `use_1m_phy` Cargo feature overrides this setting to request 1M. Dongle and split links always request 2M.

### Passkey entry

RMK supports typing a BLE passkey directly on the keyboard during pairing. This is disabled by default, and requires the `passkey_entry` Cargo feature of the `rmk` crate in addition to the configuration below.

```toml
[ble]
# Enable or disable passkey entry (default: false)
# When disabled, passkey pairing requests from the host are automatically rejected.
passkey_entry = true
# Timeout in seconds for passkey entry (default: 120, minimum: 30)
# If the user does not finish entering the passkey within this time, pairing is cancelled.
# Setting this below 30 will cause a build error.
passkey_entry_timeout = 120
```

During passkey mode, the keyboard intercepts all keypresses. Only the following keys are recognized:

| Key                         | Action                     |
| --------------------------- | -------------------------- |
| `0`–`9` (top row or numpad) | Enter a digit              |
| `Enter` / `Numpad Enter`    | Submit the 6-digit passkey |
| `Escape`                    | Cancel pairing             |
| `Backspace`                 | Delete the last digit      |

All other keys are silently discarded while passkey mode is active.

## Battery configuration

Battery configuration controls voltage measurement, charging-state detection, and an optional indicator LED. These features also work with BLE disabled.

Choose the table for the board you are configuring:

| Board            | Table                                                                |
| ---------------- | -------------------------------------------------------------------- |
| Unibody keyboard | `[battery]`                                                          |
| Split central    | `[split.central.battery]`                                            |
| Split peripheral | `[split.peripheral.battery]`, below its `[[split.peripheral]]` entry |

Configure each split board separately. Use only the split battery tables for a split keyboard; the top-level `[battery]` table is not accepted.

### Battery fields

All three tables accept the same fields. Omit inputs and outputs that your board does not have.

| Field                      | Description                                                                                                                                                             | Default                                                  |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| `battery_adc_pin`          | ADC pin connected to the battery voltage divider, or `"vddh"` for the internal VDDH input on nRF52840/nRF52833.                                                         | No voltage measurement                                   |
| `adc_divider_measured`     | Resistance between the ADC input and ground. Requires `battery_adc_pin`.                                                                                                | `1`                                                      |
| `adc_divider_total`        | Total resistance of the voltage divider. Requires `battery_adc_pin`.                                                                                                    | `1`                                                      |
| `charge_state`             | Charging-status input as `{ pin, low_active }`. Set `low_active = true` if the charger drives the pin low while charging.                                               | No charging-status input                                 |
| `charge_led`               | Indicator output as `{ pin, low_active }`. Set `low_active = true` if driving the pin low turns the LED on. Requires an ADC or charging-status input on the same board. | No indicator LED                                         |
| `battery_user_description` | Battery name exposed over BLE. A peripheral requires `battery_adc_pin` to expose its battery service.                                                                   | `"Central"` or `"Peripheral N"`, where `N` starts at `0` |

For unibody keyboards, omitted fields use the board preset; an empty `[battery]` table keeps those defaults.

For split keyboards, an omitted side table uses the board preset. An explicit table replaces it entirely; an empty table disables that side's battery inputs.

Set both divider values in the same units. For example, a divider with 806 kΩ between the battery and ADC input and 2 MΩ between the input and ground uses `2000` and `2806`. Both values must be greater than zero. With `battery_adc_pin = "vddh"`, RMK uses the internal 1:5 divider and ignores these two fields.

On nRF52 chips with an ADC, RMK sets up voltage measurement automatically. The examples below use nRF52840 pins; replace them and the divider values to match your board.

With only `charge_state` configured, RMK reports charging state without a battery percentage. The indicator LED stays on while charging, blinks below 10% when not charging, and stays off otherwise.

### Unibody keyboard

Add `[battery]` to `keyboard.toml`. This example measures voltage through an external divider and reads a charging-status pin:

```toml
[battery]
battery_adc_pin = "P0_05"
adc_divider_measured = 2000
adc_divider_total = 2806
charge_state = { pin = "P0_20", low_active = true }
# Optional indicator LED
charge_led = { pin = "P0_21", low_active = false }
battery_user_description = "Main"
```

### Split battery ADC configuration

Add a battery table to override the preset for that side. Place each `[split.peripheral.battery]` table after the corresponding `[[split.peripheral]]` entry and before the next peripheral entry. Keep each board's existing matrix and connection settings.

```toml
[split.central.battery]
battery_adc_pin = "P0_01"
adc_divider_measured = 2000
adc_divider_total = 2806
battery_user_description = "Left"

[[split.peripheral]]
# Keep this peripheral's existing board settings here.

[split.peripheral.battery]
battery_adc_pin = "P0_02"
adc_divider_measured = 2000
adc_divider_total = 2806
battery_user_description = "Right"
```

For an existing configuration with battery fields under `[ble]` or directly under a split board, see [Migrate battery configuration](../migration/v09_v10#battery-configuration-tables).

### RP2040 battery input

Set `battery_adc_pin` to an ADC-capable pin, such as `PIN_26`, and set the divider values to match your board. RP2040 voltage measurement assumes a 3.3 V ADC reference.

For a unibody board with a 1:2 divider:

```toml
[battery]
battery_adc_pin = "PIN_26"
adc_divider_measured = 1
adc_divider_total = 2
```

For a split board, put these fields in its central or peripheral battery table. RMK waits 30 seconds before each sample, including the first. If a read fails, it keeps the previous reading and retries at the next sampling interval. Boards with a different ADC reference need a custom Rust reader that publishes ADC input millivolts.

### ESP32 battery input

Set `battery_adc_pin` to an ADC1-capable GPIO for your chip and set the divider values to match your board. RMK uses calibrated voltage readings and waits 30 seconds before each sample, including the first.

For an ESP32-C3 unibody board with a 1:2 divider:

```toml
[battery]
battery_adc_pin = "GPIO0"
adc_divider_measured = 1
adc_divider_total = 2
```

For a split board, put these fields in its central or peripheral battery table. GPIO numbering and ADC support vary by chip; the pin in this example is for ESP32-C3.

Battery measurement reserves ADC1. This configuration requires RMK's ESP32 BLE initialization, which enables the radio before using the hardware random-number generator.

### Peripheral battery reporting over BLE GATT

When peripherals are configured to sample their batteries (see above), their levels are forwarded to the central over the split BLE links and re-exposed to the host through standard Battery Service instances (UUID `0x180F`) on the central's GATT server. The host sees one Battery Service instance for:

- the central's own battery level, and
- each peripheral with `battery_adc_pin` set by its own table or the board preset.

Set `battery_user_description` in each board's battery table to give its battery a name such as `"Left"` or `"Right"`. The host determines whether these names and separate battery levels appear in its interface.

The split feature uses trouble-host's default client ATT table size. To reserve more space for client-specific attributes such as CCCDs, set `TROUBLE_HOST_CLIENT_ATT_TABLE_SIZE` in the project environment, for example in `.cargo/config.toml`:

```toml
[env]
TROUBLE_HOST_CLIENT_ATT_TABLE_SIZE = "128"
```

This project-wide override takes precedence over trouble-host Cargo feature settings and can be set to the size required by the enabled services.
