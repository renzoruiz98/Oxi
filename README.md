# Oxi

A fast, lightweight coding agent for the terminal, written in Rust.

> Early development: the workspace is in place and the agent is being built
> milestone by milestone (see the issues and milestones on GitHub).

## Workspace layout

The code is split into crates so the agent core, the LLM providers, the tools
and the UI can evolve independently.

| Crate | Purpose |
|---|---|
| `oxi-cli` | The `oxi` binary: argument parsing and wiring of the other crates |
| `oxi-core` | Agent loop, sessions and configuration |
| `oxi-llm` | Provider abstraction and the Anthropic / OpenAI-compatible clients |
| `oxi-tools` | Built-in tools the agent can call (files, search, shell, web) |
| `oxi-tui` | Terminal UI used by `oxi chat` |

Intended dependency direction: `oxi-cli` depends on everything, `oxi-tui` and
`oxi-core` build on `oxi-llm` and `oxi-tools`, and the latter two do not depend
on each other. Crate dependencies are added as the code that needs them lands.

Shared dependency versions live in `[workspace.dependencies]` in the root
`Cargo.toml`, and the compiler version is pinned in `rust-toolchain.toml`.

## Build and run

```sh
cargo build
cargo run -- --help
```

## Development checks

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```
