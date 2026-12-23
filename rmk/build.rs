#[path = "./build_common.rs"]
mod common;

fn main() {
    let mut cfgs = common::CfgSet::new();
    common::set_target_cfgs(&mut cfgs);

    // `RMK_FEATURES` goes into the storage schema hash.
    // When it changes, the storage is erased.
    let mut features: Vec<String> = std::env::vars()
        .filter_map(|(key, _)| key.strip_prefix("CARGO_FEATURE_").map(str::to_lowercase))
        // These user actions use existing storage framing in both protocols.
        .filter(|feature| feature != "ergohaven_layer_cycling")
        // Delaying a report does not change the stored keymap format.
        .filter(|feature| feature != "ergohaven_delayed_english")
        // Extended advertising changes radio behavior without changing stored data.
        .filter(|feature| feature != "ext_adv")
        // Geometry and timed window switching change reports, not stored framing.
        // Keep existing Rynk layouts; Vial retains its established feature hash.
        .filter(|feature| {
            std::env::var_os("CARGO_FEATURE_ERGOHAVEN_RYNK").is_none()
                || !matches!(
                    feature.as_str(),
                    "universal_symbols_iso"
                        | "universal_symbols_iso_bit0"
                        | "universal_symbols_iso_bit1"
                        | "ergohaven_window_switching"
                )
        })
        .collect();
    features.sort();
    println!("cargo:rustc-env=RMK_FEATURES={}", features.join(","));

    // Older BLE builds included ext_adv in the signature. Preserve that exact
    // alternative while keeping all other feature and layout checks intact.
    if std::env::var_os("CARGO_FEATURE__BLE").is_some() {
        features.push("ext_adv".into());
        features.sort();
        println!("cargo:rustc-env=RMK_FEATURES_WITH_EXT_ADV={}", features.join(","));
    }
}
