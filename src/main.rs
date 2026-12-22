#[cfg(not(target_os = "macos"))]
compile_error!("whatport supports macOS only");

use std::{
    collections::HashSet, env, ffi::OsString, fs, num::NonZeroU16, os::unix::ffi::OsStrExt,
    process::ExitCode,
};

use libproc::{
    libproc::{
        bsd_info::BSDInfo,
        file_info::{ListFDs, ProcFDType, pidfdinfo},
        net_info::{SocketFDInfo, SocketInfoKind, TcpSIState},
        proc_pid::{listpidinfo, name, pidinfo},
    },
    processes::{ProcFilter, pids_by_type},
};

#[derive(Clone, Copy)]
enum Protocol {
    Tcp,
    Udp,
    Quic,
}

impl Protocol {
    fn label(self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Udp | Self::Quic => "UDP",
        }
    }

    fn local_port(self, pid: i32, fd: i32) -> Option<u16> {
        let socket = pidfdinfo::<SocketFDInfo>(pid, fd).ok()?.psi;
        let port = match (self, SocketInfoKind::from(socket.soi_kind)) {
            (Self::Tcp, SocketInfoKind::Tcp) => {
                // SAFETY: the TCP kind selects pri_tcp in the protocol union.
                let tcp = unsafe { socket.soi_proto.pri_tcp };
                if !matches!(tcp.tcpsi_state.into(), TcpSIState::Listen) {
                    return None;
                }
                tcp.tcpsi_ini.insi_lport
            }
            (Self::Udp | Self::Quic, SocketInfoKind::In)
                if socket.soi_protocol == libc::IPPROTO_UDP =>
            {
                // SAFETY: the Internet socket kind selects pri_in.
                let inet = unsafe { socket.soi_proto.pri_in };
                if matches!(self, Self::Quic)
                    && u16::from_be(inet.insi_lport as u16) != 443
                    && u16::from_be(inet.insi_fport as u16) != 443
                {
                    return None;
                }
                inet.insi_lport
            }
            _ => return None,
        };
        NonZeroU16::new(u16::from_be(port as u16)).map(NonZeroU16::get)
    }
}

fn expanded_star(args: &[OsString]) -> bool {
    // Without shell integration, a bare star arrives as directory entry names.
    let include_hidden = args.iter().any(|arg| arg.as_bytes().starts_with(b"."));
    let Ok(entries) = fs::read_dir(".") else {
        return false;
    };
    let mut names = HashSet::new();
    for entry in entries {
        let Ok(entry) = entry else { return false };
        let name = entry.file_name();
        if include_hidden || !name.as_bytes().starts_with(b".") {
            names.insert(name);
        }
    }
    !args.is_empty() && args.len() == names.len() && args.iter().all(|arg| names.remove(arg))
}

fn run() -> Result<(), String> {
    const USAGE: &str = "Usage: whatport [--tcp | --udp | --quic] [port | 'prefix*' | '*']";
    let args: Vec<_> = env::args_os().skip(1).collect();
    let mut protocol = None;
    let mut operands = Vec::new();
    for arg in args {
        let selected = match arg.to_str() {
            Some("--tcp") => Protocol::Tcp,
            Some("--udp") => Protocol::Udp,
            Some("--quic") => Protocol::Quic,
            _ => {
                operands.push(arg);
                continue;
            }
        };
        if protocol.replace(selected).is_some() {
            return Err(USAGE.into());
        }
    }
    let pattern = match operands.as_slice() {
        [] if protocol.is_some() => "*",
        [arg]
            if arg
                .to_str()
                .is_some_and(|s| s.ends_with('*') || s.parse::<NonZeroU16>().is_ok()) =>
        {
            arg.to_str().unwrap()
        }
        _ if expanded_star(&operands) => "*",
        _ => return Err(USAGE.into()),
    };
    let protocol = protocol.unwrap_or(Protocol::Tcp);
    let prefix = pattern.strip_suffix('*');
    let exact = match prefix {
        Some(digits) if digits.bytes().all(|b| b.is_ascii_digit()) => None,
        Some(_) => return Err(USAGE.into()),
        None => Some(pattern.parse::<NonZeroU16>().map_err(|_| USAGE)?.get()),
    };

    let mut rows = vec![(
        "PID".to_owned(),
        "TYPE",
        "APP".to_owned(),
        "PORT".to_owned(),
    )];
    let mut pids =
        pids_by_type(ProcFilter::All).map_err(|err| format!("Could not list processes: {err}"))?;
    pids.sort_unstable();
    for pid in pids {
        let pid = pid as i32;
        // Processes may exit or deny access while their descriptors are enumerated.
        let Ok(info) = pidinfo::<BSDInfo>(pid, 0) else {
            continue;
        };
        let Ok(fds) = listpidinfo::<ListFDs>(pid, info.pbi_nfiles as usize) else {
            continue;
        };
        let mut seen = HashSet::new();
        let mut app = None;
        for fd in fds {
            if !matches!(fd.proc_fdtype.into(), ProcFDType::Socket) {
                continue;
            }
            let Some(port) = protocol.local_port(pid, fd.proc_fd) else {
                continue;
            };
            if exact.is_some_and(|n| n != port) || !seen.insert(port) {
                continue;
            }
            let port = port.to_string();
            if port.starts_with(prefix.unwrap_or("")) {
                let app = app.get_or_insert_with(|| name(pid).unwrap_or_else(|_| "?".into()));
                rows.push((pid.to_string(), protocol.label(), app.clone(), port));
            }
        }
    }
    if rows.len() == 1 {
        let description = match protocol {
            Protocol::Tcp => "TCP listener",
            Protocol::Udp => "UDP socket",
            Protocol::Quic => "QUIC candidate",
        };
        println!("No visible {description} on port {pattern}.");
        return Ok(());
    }
    let pid_width = rows.iter().map(|row| row.0.len()).max().unwrap();
    let app_width = rows.iter().map(|row| row.2.chars().count()).max().unwrap();
    for (pid, kind, app, port) in rows {
        println!("{pid:<pid_width$}  {kind:<4}  {app:<app_width$}  {port}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
