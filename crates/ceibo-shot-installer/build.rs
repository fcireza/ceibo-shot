//! Compiles in the public key of `plugins.updater.pubkey` (the app's `tauri.conf.json`, its only
//! place). A key the app itself would not use (empty, placeholder, no section) builds a helper
//! that refuses everything.

use ceibo_shot_core::update::{base64_decode, pubkey_usable};

const CONF: &str = "../ceibo-shot-app/tauri.conf.json";

fn main() {
    println!("cargo:rerun-if-changed={CONF}");
    let conf = std::fs::read_to_string(CONF).expect("cannot read the app's tauri.conf.json");
    let conf: serde_json::Value = serde_json::from_str(&conf).expect("tauri.conf.json is not JSON");
    let mut key = conf
        .pointer("/plugins/updater/pubkey")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim();
    if pubkey_usable(key) {
        let file = base64_decode(key).and_then(|bytes| String::from_utf8(bytes).ok());
        minisign_verify::PublicKey::decode(&file.expect("usable key"))
            .expect("plugins.updater.pubkey is not a key minisign can read");
    } else {
        println!("cargo:warning=no usable updater key: the update helper will refuse everything");
        key = "";
    }
    println!("cargo:rustc-env=CEIBO_SHOT_PUBKEY={key}");
}
