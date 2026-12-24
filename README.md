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

## Examples

Find out what's listening on port 8787.

```text
$ whatport 8787
PID    TYPE  APP            PORT
12462  TCP   caveman-proxy  8787
```

Check which development servers are listening on ports starting with 80.

```text
$ whatport '80*'
PID    TYPE  APP     PORT
18342  TCP   Python  8000
20715  TCP   node    8080
```

Identify the process using UDP port 5353 for multicast DNS.

```text
$ whatport --udp 5353
PID  TYPE  APP            PORT
358  UDP   mDNSResponder  5353
```
