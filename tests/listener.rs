use std::{net::TcpListener, process::Command};

#[test]
fn finds_the_process_listening_on_a_local_port() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let prefix = &port[..port.len() - 1];
    for pattern in [port.clone(), format!("{prefix}*"), "*".into()] {
        let output = Command::new(env!("CARGO_BIN_EXE_whatport"))
            .arg(&pattern)
            .output()
            .unwrap();
        assert!(output.status.success(), "{:?}", output.stderr);
        let stdout = String::from_utf8(output.stdout).unwrap();
        let pid = std::process::id().to_string();
        assert_eq!(stdout.lines().next(), Some("PID\tTYPE\tAPP\tPORT"));
        assert!(
            stdout.lines().any(
                |row| matches!(row.split('\t').collect::<Vec<_>>().as_slice(),
        [p, "TCP", app, n] if *p == pid && !app.is_empty() && *n == port)
            ),
            "{stdout}"
        );
        if pattern.ends_with('*') {
            assert!(stdout.lines().skip(1).all(|row| {
                row.split('\t')
                    .next_back()
                    .unwrap()
                    .starts_with(pattern.trim_end_matches('*'))
            }));
        }
    }
}

#[test]
fn accepts_unquoted_star_expanded_by_the_shell() {
    let output = Command::new("/bin/sh")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-c", r#"exec "$0" *"#, env!("CARGO_BIN_EXE_whatport")])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let literal = Command::new(env!("CARGO_BIN_EXE_whatport"))
        .arg("*")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().next(),
        String::from_utf8_lossy(&literal.stdout).lines().next()
    );
}
