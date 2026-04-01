# plan-ideas

## Summary

koku is a Rust cron daemon with CLI (`ku`) that manages scheduled jobs via Unix socket IPC. Core functionality is complete: config parsing, scheduler loop, job execution with timeout/overlap/error-policies, and full CLI (init/check/status/run/pause/resume/reload). The project has 2 commits and a working codebase with comprehensive tests. Uncommitted Cargo.toml metadata changes (license, repository, muzan version pin) need to be committed.

## Action Items

- [ ] Commit uncommitted Cargo.toml changes (license, repository URL, muzan version)
- [ ] Create GitHub repo and push (referenced as github.com/mrgnw/koku in Cargo.toml but doesn't exist yet)
- [ ] Publish muzan to crates.io (currently path dep only, blocks koku publishing)
- [ ] Add `ku log <name>` subcommand for per-job log viewing
- [ ] Add `ku daemon run` foreground mode (currently starts daemon in foreground; `start` needs daemonization via muzan)
- [ ] Test full daemon lifecycle end-to-end (start/stop/status/reload)
- [ ] Add integration tests for IPC client-server communication
- [ ] Add `--version` flag to CLI
- [ ] Set up CI (cargo test, cargo clippy, cargo fmt --check)
- [ ] Implement notification hooks (on_failure command per job)
- [ ] Add env vars per job in config
- [ ] Consider timed pause (`ku pause <name> --hours 24`)
- [ ] Consider random schedule jitter support

## Detailed Assessment

### Project Status

Core v1 is functionally complete. The scheduler, config, state machine, IPC, CLI, and daemon modules are all implemented and working. The codebase has good test coverage for config parsing, duration parsing, state transitions (continue/backoff/stop policies), scheduler loading/reloading, and cron expression handling. The main gap is that it hasn't been published or pushed to a remote yet, and there are no integration tests for the full daemon lifecycle.

### Git Status

Branch: `main`. Dirty -- 1 modified file:
- `Cargo.toml`: added `license = "MIT"`, `repository = "https://github.com/mrgnw/koku"`, and pinned muzan to `version = "0.1.0"` alongside existing path dep.

No remote configured.

### Last Activity

Last commit: 2026-02-18 (5 days ago). All source files modified within the last 7 days.

### Existing Plans & TODOs

PLAN.md contains a thorough architecture doc and a "Future (post-v1)" section:
- `ku log <name>` -- per-job log viewing (requires per-job log files)
- Notification hooks (`on_failure` command per job, webhook support)
- Timed pause (`ku pause <name> --hours 24`)
- Random schedule jitter (Jobber's `R`, Cronie's `~`)
- Env vars per job in config

No TODO/FIXME comments in source code. No todos/ folder.

### Remaining Work

**Publishing & distribution:**
- Push to GitHub (repo URL already in Cargo.toml)
- Publish muzan dependency to crates.io (currently `path = "../muzan"` only)
- Set up CI pipeline
- Consider homebrew formula or cargo-binstall support

**Testing:**
- Integration tests for daemon start/stop lifecycle
- IPC round-trip tests (client connects, sends request, gets response)
- End-to-end test: daemon running jobs on schedule

**Missing CLI features:**
- `ku log <name>` needs per-job log file output (currently all goes to tracing subscriber)
- `ku daemon status` is defined in PLAN.md but routes through muzan's DaemonCommand
- `--version` flag

**Code improvements:**
- Per-job log files (prerequisite for `ku log`)
- Graceful shutdown handling (SIGTERM/SIGINT in scheduler loop)
- State persistence across daemon restarts (currently in-memory only)

### Ideas & Considerations

- The muzan dependency is a local path dep. Until muzan is published, koku can't be published to crates.io or installed without the sibling directory.
- The kagaya web dashboard integration is mentioned but kagaya is a separate project. The IPC protocol is ready for it.
- State is entirely in-memory. A daemon restart loses all job history. Consider optional state persistence to a file.
- The backoff cap is 2^10 = 1024s (~17 min), which matches the README claim. Good.
- The 1-second poll interval in the scheduler loop is simple and effective for cron-level granularity.
