# whatport

Find processes listening on TCP ports or using local UDP ports on macOS. Each row shows a process ID, protocol, application name, and port visible to your user.

## Install

With Rust and Cargo installed, run this from the project directory:

```sh
cargo install --path .
```

## Usage

```sh
whatport 8080    # Exact port
whatport '10*'   # Ports starting with 10, including 10, 1000, and 1024
whatport '*'     # All listening TCP ports (TCP is the default)
whatport --tcp    # All listening TCP ports
whatport --udp    # All bound UDP ports, including connected UDP sockets
whatport --udp 53 # Processes using local UDP port 53
whatport --udp '10*' # Local UDP ports starting with 10
whatport --quic   # UDP sockets with local or remote port 443
```

`--quic` identifies candidates by port. Other UDP traffic can use port 443, and QUIC can use other ports. The table and optional port filter use the local port.

For example, a local server on port 8080 might produce:

```text
PID  TYPE  APP    PORT
123  TCP   httpd  8080
```

Quote wildcard patterns to prevent the shell from expanding them into filenames. To use bare wildcards in an interactive Bash or Zsh session, load the helper from the project directory:

```sh
source ./whatport-shell.sh
whatport *
```
