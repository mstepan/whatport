# Working on whatport

- Keep the CLI focused on macOS TCP listeners and bound UDP sockets. The lookup in `src/main.rs` uses the `libproc` crate to inspect process file descriptors.
- Preserve exact-port, prefix, and all-port queries when changing argument handling. Check `whatport-shell.sh` for the interactive Bash and Zsh behavior.
- Run `cargo fmt --check` and `cargo test` on macOS after Rust changes. The integration tests in `tests/listener.rs` use a live loopback listener and exercise shell wildcard expansion.
- Update the usage examples in `README.md` when command syntax or output changes.

## Git workflow

Work directly on `main`. Review all pending changes with `git status` and `git diff`, run the applicable checks, and commit the completed changes on `main`. Push with `git push origin main`.
