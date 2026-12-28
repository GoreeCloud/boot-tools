# GoreeCloud Boot Tools

Diagnose. Repair. Restore.

Native offline-first bootable recovery utility suite. All standalone products are named **BootTool <Purpose>**. This monorepo is separate from [GoreeCloud Boot](https://github.com/GoreeCloud/boot), the media creation tool. Current status: development foundation only; no bootable image, disk operation, firmware update or recovery utility is implemented. Planned targets: Linux-based live x86-64 and board-qualified ARM64, standalone UEFI where applicable; no platform runtime support is claimed. The catalog CLI is a host-side read-only development utility.

Build/test: Rust 1.85.0 (interim; Codi-first when qualified), no external crate dependencies. Run `cargo test --locked --offline` and `cargo run --locked --offline -- list`. Use `show rescue` for an individual catalog entry. See [roadmap](docs/ROADMAP.md), [integrations](docs/INTEGRATIONS.md), [security](SECURITY.md) and [tool catalog](catalog.tsv). No accounts, network or telemetry are needed for the current code. No external code or assets incorporated. Apache-2.0 applies to original code and documentation; future bundled components require separate rights review.
