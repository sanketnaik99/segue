# Working on Headset Switcher

This is a Windows desktop utility built with Rust 2024, `gpui`, and `gpui_platform`. Read [the design](docs/design.md) and [the hardware observations](docs/hardware.md) before changing device detection or routing.

## Project boundaries

- Manage playback defaults only. Game handles Console and Multimedia. Chat handles Communications. The chosen speakers handle all three when the headset is off.
- Treat the wireless link and the availability of Windows playback devices as separate inputs. Both BlackShark outputs can remain active when the headset is powered off.
- Preserve current defaults when the connection is unknown or a target is ambiguous. Never pick the first device labeled "Speakers". Both BlackShark devices also use that label.
- Keep machine-specific endpoint IDs, settings, and raw device dumps out of version control. Use synthetic IDs in tests.

## Implementation

- Keep GPUI rendering in the foreground and Windows device I/O on a worker. Keep routing decisions in plain Rust so tests can run without hardware or a window.
- Confine COM and other unsafe Windows calls to the platform code. Document thread, lifetime, and allocation requirements at each unsafe boundary.
- Keep `examples/outputs.rs` read-only. Normal builds, tests, and diagnostics must leave Windows defaults and sign-in registration unchanged.
- Use the GPUI versions in `Cargo.lock`. Check the matching local crate examples when working on UI APIs. Keep the lockfile with dependency changes.
- Keep the README accurate about what runs today. Record verified device behavior separately from design proposals.

## Verification

Run from the repository root after Rust changes.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

For routing changes, cover both power states with the same active endpoints, incomplete device lists, unknown connection state, missing speakers, and repeated events. Use the [hardware checklist](docs/hardware.md) for behavior that needs the actual headset. Report which checks were run and which remain unverified.
