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

#[test]
fn updater_is_bound_to_the_verified_beta_channel() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let updater = &config["plugins"]["updater"];
    assert_eq!(config["bundle"]["createUpdaterArtifacts"], true);
    assert_eq!(
        config["bundle"]["windows"]["nsis"]["installMode"],
        "currentUser"
    );
    assert_eq!(updater["requireSignedVersion"], true);
    assert_eq!(updater["windows"]["installMode"], "quiet");
    assert_eq!(
        updater["endpoints"],
        serde_json::json!([
            "https://github.com/nabilrizal/certiforge/releases/download/beta/latest-beta.json"
        ])
    );
    let key = updater["pubkey"].as_str().unwrap();
    assert!(key.starts_with("dW50cnVzdGVk") && key.len() > 100);
}

#[test]
fn desktop_release_workflow_pins_actions_and_guards_signing() {
    let workflows = [
        include_str!("../../../.github/workflows/ci.yml"),
        include_str!("../../../.github/workflows/desktop-release.yml"),
        include_str!("../../../.github/workflows/release.yml"),
        include_str!("../../../.github/workflows/verify-desktop-alpha.yml"),
    ];
    for workflow in workflows {
        for line in workflow
            .lines()
            .filter(|line| line.trim_start().starts_with("- uses: "))
        {
            let revision = line
                .split_once('@')
                .unwrap()
                .1
                .split_whitespace()
                .next()
                .unwrap();
            assert!(
                revision.len() == 40 && revision.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "{line}"
            );
        }
    }
    let (package, publish) = workflows[1].split_once("  publish:").unwrap();
    assert!(!package.contains("TAURI_SIGNING_PRIVATE_KEY"));
    assert!(
        publish.contains("needs: [package, clean-install]")
            && publish.contains("environment: release")
    );
    assert!(publish.contains("secrets.TAURI_SIGNING_PRIVATE_KEY"));
    assert!(publish.contains("--draft --prerelease") && publish.contains("--draft=false"));
}
