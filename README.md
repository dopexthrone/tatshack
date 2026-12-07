# TatShack

A Rust library for the parts of a tattoo project I deal with in the studio. It covers booking, deposits, consultations, design approval, sessions, and healing. I wanted those steps to have names and rules I could reuse across tools.

The crate checks records when you create them. A booking agreement, a deposit, and a healed result each have their own types and rules. The repository contains the domain model. A studio app would still need its own storage and interface.

## Try it

Run this from the repository root with Rust and Cargo installed.

```sh
cargo test -p tatshack-core
```

Start with the [deposit lifecycle](crates/core/src/deposit_lifecycle.rs) for a small example, or read the [architecture notes](docs/architecture.md) for how the pieces fit together.
