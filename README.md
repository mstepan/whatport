# whatport

Find processes listening on TCP ports or using local UDP ports on macOS. Each row shows a process ID, protocol, application name, and port visible to your user.

## Install

With Rust and Cargo installed, run this from the project directory:

```sh
cargo install --path .
```

## Usage

```sh
whatport         # All listening TCP ports
whatport 8080    # Exact TCP port
whatport '80*'   # TCP ports starting with 80, including 80, 8000, and 8080
whatport '*'     # Same as whatport
whatport --tcp    # All listening TCP ports
whatport --udp    # All bound UDP ports, including connected UDP sockets
whatport --udp 53 # Processes using local UDP port 53
whatport --udp '10*' # Local UDP ports starting with 10
```

For example, a local server on port 8080 might produce:

```text
PID  TYPE  APP    PORT
123  TCP   httpd  8080
```

Quote wildcard patterns so the shell passes them to whatport without expanding them into filenames.
