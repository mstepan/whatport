#[cfg(not(target_os = "macos"))]
compile_error!("whatport supports macOS only");

use std::{collections::HashSet, env, ffi::OsString, num::NonZeroU16, process::ExitCode};

use libproc::{
    libproc::{
        bsd_info::BSDInfo,
        file_info::{ListFDs, ProcFDInfo, ProcFDType, pidfdinfo},
        net_info::{SocketFDInfo, SocketInfoKind, TcpSIState},
        proc_pid::{listpidinfo, name, pidinfo},
    },
    processes::{ProcFilter, pids_by_type},
};

const UNDEFINED_APP_NAME: &str = "?";

struct PortInfoLine {
    pid: String,
    kind: &'static str,
    app: String,
    port: String,
}

#[derive(Clone, Copy)]
enum Protocol {
    Tcp,
    Udp,
}

impl Protocol {
    fn from_flags(flags: &[OsString]) -> Option<Self> {
        match flags {
            [] => Some(Self::Tcp),
            [flag] if flag == "--tcp" => Some(Self::Tcp),
            [flag] if flag == "--udp" => Some(Self::Udp),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Tcp => "TCP listener",
            Self::Udp => "UDP socket",
        }
    }

    fn matching_port(
        self,
        pid: i32,
        fd: ProcFDInfo,
        exact: Option<u16>,
        seen: &mut HashSet<u16>,
    ) -> Option<u16> {
        if !matches!(fd.proc_fdtype.into(), ProcFDType::Socket) {
            return None;
        }
        let port = self.local_port(pid, fd.proc_fd)?;
        if exact.is_some_and(|n| n != port) || !seen.insert(port) {
            return None;
        }
        Some(port)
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
            (Self::Udp, SocketInfoKind::In) if socket.soi_protocol == libc::IPPROTO_UDP => {
                // SAFETY: the Internet socket kind selects pri_in.
                unsafe { socket.soi_proto.pri_in.insi_lport }
            }
            _ => return None,
        };
        NonZeroU16::new(u16::from_be(port as u16)).map(NonZeroU16::get)
    }
}

const USAGE: &str = "Usage: whatport [--tcp | --udp] [port | 'prefix*' | '*']";

fn run() -> Result<(), String> {
    let (flags, operands): (Vec<_>, Vec<_>) = env::args_os()
        .skip(1)
        .partition(|arg| arg.as_encoded_bytes().starts_with(b"--"));

    let protocol = Protocol::from_flags(&flags).ok_or(USAGE)?;

    let pattern = match operands.as_slice() {
        [] => "*",
        [arg] => arg.to_str().ok_or(USAGE)?,
        _ => return Err(USAGE.into()),
    };
    let prefix = pattern.strip_suffix('*');
    let exact = match prefix {
        Some(digits) if digits.bytes().all(|b| b.is_ascii_digit()) => None,
        Some(_) => return Err(USAGE.into()),
        None => Some(pattern.parse::<NonZeroU16>().map_err(|_| USAGE)?.get()),
    };

    let rows = gather_process_info(protocol, exact, prefix.unwrap_or(""))?;
    if rows.is_empty() {
        println!("No visible {} on port {}.", protocol.description(), pattern);
    } else {
        print_table(&rows);
    }
    Ok(())
}

fn gather_process_info(
    protocol: Protocol,
    exact: Option<u16>,
    prefix: &str,
) -> Result<Vec<PortInfoLine>, String> {
    let mut pids =
        pids_by_type(ProcFilter::All).map_err(|err| format!("Could not list processes: {err}"))?;
    pids.sort_unstable();
    let mut rows = Vec::with_capacity(pids.len());
    for pid in pids {
        let pid = pid as i32;
        // Processes may exit or deny access while their descriptors are enumerated.
        let Ok(fds) = process_fds(pid) else {
            continue;
        };
        let mut seen = HashSet::new();

        for fd in fds {
            let Some(port) = protocol.matching_port(pid, fd, exact, &mut seen) else {
                continue;
            };
            let port = port.to_string();
            if port.starts_with(prefix) {
                rows.push(PortInfoLine {
                    pid: pid.to_string(),
                    kind: protocol.label(),
                    app: app_name_by_pid(pid),
                    port,
                });
            }
        }
    }
    Ok(rows)
}

fn process_fds(pid: i32) -> Result<Vec<ProcFDInfo>, String> {
    let info = pidinfo::<BSDInfo>(pid, 0)?;
    listpidinfo::<ListFDs>(pid, info.pbi_nfiles as usize)
}

fn app_name_by_pid(pid: i32) -> String {
    name(pid).unwrap_or_else(|_| UNDEFINED_APP_NAME.into())
}

fn print_table(rows: &[PortInfoLine]) {
    let pid_column_width = rows
        .iter()
        .map(|row| row.pid.len())
        .fold("PID".len(), usize::max);
    let app_column_width = rows
        .iter()
        .map(|row| row.app.chars().count())
        .fold("APP".len(), usize::max);
    let print_row = |pid: &str, kind: &str, app: &str, port: &str| {
        println!("{pid:<pid_column_width$}  {kind:<4}  {app:<app_column_width$}  {port}");
    };

    print_row("PID", "TYPE", "APP", "PORT");
    for row in rows {
        print_row(&row.pid, row.kind, &row.app, &row.port);
    }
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
