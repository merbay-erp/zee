use std::path::PathBuf;
use std::process::Command;
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("kanonik depo kökü")
}
#[test]
#[cfg_attr(not(unix), ignore = "Unix owned process cancellation preparation")]
fn service_fault_hazirlik() {
    let status = Command::new("python3")
        .args(["-I", "-B"])
        .arg(root().join("scripts/tests/service-fault-test.py"))
        .status()
        .expect("Python preparation");
    assert!(status.success());

    let dns = Command::new("python3")
        .args(["-I", "-B"])
        .arg(root().join("scripts/tests/service-fault-dns-test.py"))
        .arg(env!("CARGO_BIN_EXE_dil"))
        .output()
        .expect("gerçek dil sürecinde DNS bekleme ve iptal");
    let report = String::from_utf8_lossy(&dns.stderr);
    assert!(dns.status.success(), "{report}");
    assert!(
        report.contains("\nRan 2 tests in ") && report.trim_end().ends_with("\nOK"),
        "UDP ve TCP iptal vakaları atlanamaz: {report}"
    );
    assert!(dns.stdout.is_empty());
}
#[test]
#[ignore = "dedicated exact-clean two-native-worker fault campaign"]
fn service_fault_native() {
    assert_eq!(std::env::consts::FAMILY, "unix");
    let sha = std::env::var("ZEE_NATIVE_WAVE_SHA").expect("exact clean SHA");
    let hash = std::env::var("ZEE_NATIVE_WAVE_BINARY_SHA256").expect("native binary hash");
    let out = std::env::var("ZEE_SERVICE_FAULT_OUT").expect("fresh private-parent output");
    let status = Command::new("python3")
        .args(["-I", "-B"])
        .arg(root().join("scripts/tests/service-fault-native.py"))
        .arg("--repo")
        .arg(root())
        .args(["--sha", &sha, "--dil", env!("CARGO_BIN_EXE_dil")])
        .args(["--binary-sha256", &hash, "--out", &out])
        .status()
        .expect("actual native fault wave");
    assert!(status.success());
}
