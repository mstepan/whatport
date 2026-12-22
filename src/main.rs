#[cfg(not(target_os = "macos"))]
compile_error!("whatport supports macOS only");

use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    fs,
    num::NonZeroU16,
    os::unix::ffi::OsStrExt,
    process::{Command, ExitCode},
};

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
    const USAGE: &str = "Usage: whatport <port | 'prefix*' | '*'>";
    let args: Vec<_> = env::args_os().skip(1).collect();
    let pattern = match args.as_slice() {
        [arg]
            if arg
                .to_str()
                .is_some_and(|s| s.ends_with('*') || s.parse::<NonZeroU16>().is_ok()) =>
        {
            arg.to_str().unwrap()
        }
        _ if expanded_star(&args) => "*",
        _ => return Err(USAGE.into()),
    };
    let prefix = pattern.strip_suffix('*');
    let selector = match prefix {
        Some(digits) if digits.bytes().all(|b| b.is_ascii_digit()) => "-iTCP".to_owned(),
        Some(_) => return Err(USAGE.into()),
        None => format!(
            "-iTCP:{}",
            pattern.parse::<NonZeroU16>().map_err(|_| USAGE)?
        ),
    };

    let output = Command::new("/usr/sbin/lsof")
        .args(["-nP", "-a", &selector, "-sTCP:LISTEN", "-Fpcn"])
        .output()
        .map_err(|err| format!("Could not run lsof: {err}"))?;
    if output.status.code() == Some(1) && output.stdout.is_empty() && output.stderr.is_empty() {
        println!("No visible TCP listener on port {pattern}.");
        return Ok(());
    }
    if !output.status.success() {
        return Err(format!(
            "lsof failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    let mut seen = HashSet::new();
    let mut rows = vec![("PID", "TYPE", "APP", "PORT")];
    let mut app = "";
    let fields = String::from_utf8_lossy(&output.stdout);
    let mut pid = "";
    for field in fields.lines() {
        if let Some(value) = field.strip_prefix('p') {
            pid = value;
        } else if let Some(value) = field.strip_prefix('c') {
            app = value;
        } else if let Some((_, port)) = field
            .strip_prefix('n')
            .and_then(|name| name.rsplit_once(':'))
        {
            if port.starts_with(prefix.unwrap_or("")) && seen.insert((pid, port)) {
                rows.push((pid, "TCP", app, port));
            }
        }
    }
    if seen.is_empty() {
        println!("No visible TCP listener on port {pattern}.");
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
