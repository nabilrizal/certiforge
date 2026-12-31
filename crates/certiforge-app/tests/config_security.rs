#[test]
fn editor_configuration_has_no_web_or_filesystem_permission() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let capabilities: serde_json::Value =
        serde_json::from_str(include_str!("../capabilities/main.json")).unwrap();
    let csp = config["app"]["security"]["csp"].as_str().unwrap();
    assert!(csp.contains("default-src 'self'") && !csp.contains("unsafe-eval"));
    assert!(!csp.replace("http://ipc.localhost", "").contains("://"));
    assert_eq!(config["app"]["withGlobalTauri"], false);
    assert_eq!(config["app"]["windows"][0]["minWidth"], 1024);
    assert!(
        !capabilities["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| { value.as_str().unwrap().starts_with("fs:") })
    );
}
