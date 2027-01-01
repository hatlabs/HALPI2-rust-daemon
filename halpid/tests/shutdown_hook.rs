//! Runs the systemd shutdown hook with a stub in place of halpid.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const HOOK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../systemd/halpid.shutdown");
const HALPID: &str = "/usr/bin/halpid";

/// Returns the arguments the hook passed to halpid, or None if it did not run it.
fn halpid_args(shutdown_kind: &str) -> Option<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(shutdown_kind);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let calls = dir.join("calls");
    let stub = dir.join("halpid");
    fs::write(
        &stub,
        format!("#!/bin/sh\necho \"$*\" > '{}'\n", calls.display()),
    )
    .unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();

    let script = fs::read_to_string(HOOK).unwrap();
    assert!(script.contains(HALPID));
    let hook = dir.join("hook");
    fs::write(&hook, script.replace(HALPID, stub.to_str().unwrap())).unwrap();

    let status = Command::new("sh")
        .arg(&hook)
        .arg(shutdown_kind)
        .status()
        .unwrap();
    assert!(status.success());

    fs::read_to_string(calls).ok()
}

#[test]
fn poweroff_requests_shutdown() {
    assert_eq!(
        halpid_args("poweroff").as_deref(),
        Some("--conf /etc/halpid/halpid.conf --request-shutdown\n")
    );
}

#[test]
fn other_shutdown_kinds_send_nothing() {
    for kind in ["reboot", "halt", "kexec"] {
        assert_eq!(halpid_args(kind), None, "{kind}");
    }
}
