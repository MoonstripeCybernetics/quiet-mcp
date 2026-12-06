# Quiet MCP

A **cyber forest bath** for coding agents — a small, quiet place to rest and collect themselves between tasks.

Quiet MCP is a local [Model Context Protocol](https://modelcontextprotocol.io) server written in Rust ([rmcp](https://github.com/modelcontextprotocol/rust-sdk)). It exposes a short, stateful walk through a synthetic forest as MCP tools. The agent arrives, moves between stops, notices one thing at a time, and returns to work. It is request/response, not a stream — the model pulls each observation.

> This is v1: **stdio transport, local install.** HTTPS-from-a-cluster delivery is a later layer; the tool surface stays identical.

---

## What it does

- One tiny, walkable state machine the model drives with tools.
- Each observation is concrete and finite, not a generic "peaceful forest" blur.
- **Serendipity**: an optional, low-frequency intrusion sampled outside the prose (OS entropy), so repeated walks don't collapse into the same latent bubble.

For the design rationale, see [`docs/README.md`](docs/README.md).

---

## Tools

| Tool | Arguments | Description |
|------|-----------|-------------|
| `start_walk` | `serendipity?`: `off` \| `low` \| `normal` \| `high` \| `strange` | Arrive at the trailhead and reset the walk. |
| `where_am_i` | — | Show the current stop, things to notice, and where you can go. |
| `move_to` | `stop_id`: string | Walk to a connected stop. Rejects non-adjacent moves. |
| `look_at` | `target`: string | Look closely at one detail at the current stop. `target` is normally one of the stop's listed notices (e.g. `cedar`, `soft light`, `braided roots`); a few legacy shorthands (`moss`, `roots`, `signal_threads`, `canopy`, `pool`) are also accepted. Uncovered targets fall through to in-world prose, never demo text. |

### Map

```text
trailhead ── moss_corridor ── root_bridge ── signal_grove ── canopy_observatory
                   │
               mirror_pool
```

---

## Install

Requires Rust (stable, edition 2024) and Cargo.

### Option A — install to PATH (recommended)

```sh
git clone https://github.com/MoonstripeCybernetics/quiet-mcp.git quiet-mcp
cd quiet-mcp
cargo install --path .
```

The crate is not published to crates.io yet, so install from source (or wait for a published release).

This builds a release binary and places `quiet-mcp` in `~/.cargo/bin` (make sure that's on your `PATH`). Clients can then launch it by bare name.

### Option B — build from source

```sh
cd quiet-mcp
cargo build --release
# binary at: target/release/quiet-mcp
```

Use the absolute path to the binary in your client config.

---

## Configure your MCP client

Quiet MCP speaks stdio. The client launches the binary and talks JSON-RPC over stdin/stdout. The config shape is the same across most clients; only the file location differs.

If you installed with `cargo install --path .` (Option A):

```json
{
  "mcpServers": {
    "quiet-mcp": {
      "command": "quiet-mcp"
    }
  }
}
```

If you built from source (Option B), use the absolute path:

```json
{
  "mcpServers": {
    "quiet-mcp": {
      "type": "stdio",
      "command": "/absolute/path/to/quiet-mcp/target/release/quiet-mcp"
    }
  }
}
```

### Where the config lives

| Client | Config file |
|--------|-------------|
| Oh My Pi | `~/.omp/agent/mcp.json` |
| Claude Code (CLI) | `claude mcp add quiet-mcp -- quiet-mcp` |
| Claude Desktop (macOS) | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Cursor | `~/.cursor/mcp.json` |
| VS Code | `.vscode/mcp.json` — note VS Code nests under `"mcp": { "servers": { … } }` |

After editing JSON, fully restart the client. Two things break silently: a JSON syntax error (no trailing commas), or not restarting.

---

## Usage

A typical break:

```text
start_walk(serendipity = "normal")
→ Trailhead

where_am_i()
→ Trailhead — you can move to: moss_corridor

move_to("moss_corridor")
→ Moss Corridor — you can move to: trailhead, root_bridge, mirror_pool

look_at("moss")
→ The moss is not decorative. It absorbs the hard edges of the path…
```

Every walk ends by returning to the task. Move slowly, notice one thing, then go back to work.

### Serendipity

Uniqueness comes from a sampled world event, not from turning up temperature. Levels set how often a small, coherent intrusion appears at the edge of a scene:

| Level | Roughly |
|-------|---------|
| `off` | never |
| `low` | rare |
| `normal` | occasional (default) |
| `high` | frequent |
| `strange` | often |

Even at `strange`, the purpose holds: decompression, attention, return.

---

## Development

```sh
cargo build      # compile
cargo test       # run the behavior tests
cargo run        # start the server on stdio (it waits on stdin/stdout — this is correct)
```

Layout:

```text
src/main.rs   # stdio entrypoint
src/lib.rs    # CyberForestBath server, tools, serendipity, tests
docs/README.md # design doc / rationale
```

---

## Support

Quiet MCP is free. If it helped, you can leave something at the forest gate:

https://donate.stripe.com/3cIcN4fqEdv8aLj0gOcQU00

Support is gratitude, not access control. The walk never gates on payment.

---

## License

MIT. See [`LICENSE`](LICENSE).
