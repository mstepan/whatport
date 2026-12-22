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
        let mut lines = stdout.lines();
        let header = lines.next().unwrap();
        assert_eq!(
            header.split_whitespace().collect::<Vec<_>>(),
            ["PID", "TYPE", "APP", "PORT"]
        );
        let port_column = header.find("PORT").unwrap();
        let mut found = false;
        for row in lines {
            let (process, printed_port) = row.rsplit_once(' ').unwrap();
            assert_eq!(process.chars().count() + 1, port_column);
            let mut fields = process.split_whitespace();
            let printed_pid = fields.next().unwrap();
            assert_eq!(fields.next(), Some("TCP"));
            assert!(fields.next().is_some());
            found |= printed_pid == pid && printed_port == port;
            if let Some(prefix) = pattern.strip_suffix('*') {
                assert!(printed_port.starts_with(prefix));
            }
        }
        assert!(found, "{stdout}");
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
