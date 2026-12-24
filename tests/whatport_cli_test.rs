use std::{net::TcpListener, process::Command};

#[test]
fn finds_the_process_listening_on_a_local_port() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let prefix = &port[..port.len() - 1];
    let prefix_pattern = format!("{prefix}*");
    for pattern in [
        None,
        Some(port.as_str()),
        Some(prefix_pattern.as_str()),
        Some("*"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_whatport"))
            .args(pattern)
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
            if let Some(prefix) = pattern.and_then(|s| s.strip_suffix('*')) {
                assert!(printed_port.starts_with(prefix));
            }
        }
        assert!(found, "{stdout}");
    }
}

#[test]
fn rejects_filenames_from_shell_expansion() {
    let output = Command::new("/bin/sh")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-c", r#"exec "$0" *"#, env!("CARGO_BIN_EXE_whatport")])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stderr.starts_with(b"Usage:"));
}

#[test]
fn lists_only_the_selected_protocol() {
    let udp = std::net::UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    let tcp = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    for (flag, port, label) in [
        ("--udp", udp.local_addr().unwrap().port(), "UDP"),
        ("--tcp", tcp.local_addr().unwrap().port(), "TCP"),
    ] {
        let port = port.to_string();
        let prefix = format!("{}*", &port[..port.len() - 1]);
        for pattern in [None, Some(port.as_str()), Some(prefix.as_str())] {
            let output = Command::new(env!("CARGO_BIN_EXE_whatport"))
                .arg(flag)
                .args(pattern)
                .output()
                .unwrap();
            assert!(output.status.success());
            let stdout = String::from_utf8(output.stdout).unwrap();
            let pid = std::process::id().to_string();
            let mut found = false;
            for row in stdout.lines().skip(1) {
                let mut fields = row.split_whitespace();
                let owner = fields.next().unwrap();
                assert_eq!(fields.next(), Some(label));
                let local = fields.next_back().unwrap();
                if pattern == Some(port.as_str()) {
                    assert_eq!(local, port);
                }
                if pattern == Some(prefix.as_str()) {
                    assert!(local.starts_with(prefix.trim_end_matches('*')));
                }
                found |= owner == pid && local == port;
            }
            assert!(found, "{stdout}");
        }
    }
}

#[test]
fn rejects_multiple_protocol_flags() {
    for flags in [["--tcp", "--udp"], ["--udp", "--udp"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_whatport"))
            .args(flags)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stderr.starts_with(b"Usage:"));
    }
}
