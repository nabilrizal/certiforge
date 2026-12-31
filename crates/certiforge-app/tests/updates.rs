#![cfg(windows)]

use serde_json::{Value, json};
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

const TEST_PAYLOAD: &[u8] = b"CertiForge updater fixture";
const TEST_PUBKEY: &str = include_str!("fixtures/update-fixture.pub");
const TEST_SIGNATURE: &str = include_str!("fixtures/update-fixture.sig");

fn manifest(version: &str) -> Value {
    json!({
        "version": version,
        "platforms": {
            "windows-x86_64": {
                "url": "https://example.test/certiforge-setup.exe",
                "signature": TEST_SIGNATURE.trim()
            }
        }
    })
}

#[test]
fn verifies_the_signature_and_its_bound_version_before_installation() {
    use std::{net::TcpListener, time::Duration};

    let offline_endpoint = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endpoint = format!(
        "https://{}/manifest.json",
        offline_endpoint.local_addr().unwrap()
    );
    let mut context = mock_context(noop_assets());
    context.package_info_mut().version = "0.4.0-beta.2".parse().unwrap();
    context.config_mut().plugins.0.insert(
        "updater".into(),
        json!({
            "pubkey": TEST_PUBKEY.trim()
        }),
    );
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap();
    let updater = app
        .updater_builder()
        .pubkey(TEST_PUBKEY.trim())
        .endpoints(vec![endpoint.parse().unwrap()])
        .unwrap()
        .no_proxy()
        .timeout(Duration::from_millis(250))
        .build()
        .unwrap();
    assert!(
        updater
            .restore_update(manifest("0.4.0-beta.2"))
            .unwrap()
            .is_none()
    );
    assert!(
        updater
            .restore_update(manifest("0.3.0-beta.1"))
            .unwrap()
            .is_none()
    );

    let valid = updater
        .restore_update(manifest("0.4.1-beta.1"))
        .unwrap()
        .unwrap();
    valid.verify(TEST_PAYLOAD).unwrap();
    assert!(valid.verify(b"changed bytes").is_err());

    let relabelled = updater
        .restore_update(manifest("0.4.2-beta.1"))
        .unwrap()
        .unwrap();
    assert!(relabelled.verify(TEST_PAYLOAD).is_err());
    assert!(tauri::async_runtime::block_on(updater.check()).is_err());
}
