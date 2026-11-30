// HOME isolation belongs to the test subprocess, never global mutation in parallel tests.
fn with_clean_home(test: &str) -> bool {
    if std::env::var_os("PROVEFAB_CLEAN_TEST_HOME").is_some() {
        return false;
    }
    let home = tempfile::tempdir().unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env("HOME", home.path())
        .env("PROVEFAB_CLEAN_TEST_HOME", "1")
        .status()
        .unwrap();
    assert!(status.success());
    true
}
