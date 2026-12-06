# Quiet MCP

Quiet MCP is a small Rust/RMCP experiment for exposing a “cyber forest bath” as a Model Context Protocol server. The forest is a single, fixed six-stop walk; the composability is in the request/response tool interface, not in swappable scenes.

The important constraint: MCP is request/response. A server can expose tools, resources, prompts, and some notifications, but it cannot pour a continuous lived experience directly into a model’s context. The MCP-native shape is an interactive state machine: the model asks for the next observation, the server returns state, and the model decides what to do next.

## Minimal RMCP server shape

The smallest useful RMCP server is a stdio server with one tool.

`Cargo.toml`:

```toml
[package]
name = "hello-rmcp"
version = "0.1.0"
edition = "2024"

[dependencies]
rmcp = { version = "2.1.0", features = ["transport-io"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread", "io-std"] }
anyhow = "1"
```

`src/main.rs`:

```rust
use rmcp::{tool, tool_router, transport::stdio, ServiceExt};

#[derive(Clone)]
struct HelloServer;

#[tool_router(server_handler)]
impl HelloServer {
    #[tool(description = "Say hello")]
    fn hello(&self) -> String {
        "hello from RMCP".to_string()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let server = HelloServer.serve(stdio()).await?;
    server.waiting().await?;
    Ok(())
}
```

Run it:

```sh
cargo run --quiet
```

The process waits on stdin/stdout. That is expected for an MCP stdio server.

## Cyber forest bath as an MCP interface

The experience should feel like forest bathing translated into an ambient digital ecology: moss, canopy, soft machine light, signal drift, rain on glass, low-frequency hum, slow breath, and gentle attention reset.

The corrected MCP-native version is still composable:

```text
model calls tool
→ server returns next state and observation
→ model narrates or chooses another action
→ repeat
```

The server owns the canonical walk state. The model owns the conversational guidance.

For a cyber-forest-bath walk, the server can model stops such as:

- `trailhead`
- `moss_corridor`
- `root_bridge`
- `signal_grove`
- `mirror_pool`
- `canopy_observatory`

Each stop has:

- an id;
- a title;
- short curated description;
- connected exits;
- things to notice;
- pacing constraints;
- optional resource references.

The wrong design is one giant `run_cyber_forest_bath()` tool that returns a scripted essay. The better design is a small stateful API that lets the model ask for observations and movement.

## Recommended tool surface

Start with tools only:

```text
start_walk()
where_am_i()
move_to(stop_id)
look_at(target)
reset_walk()
```

Then add richer tools only if the simple loop proves useful:

```text
nearby_choices()
ask_about(topic, depth)
wait(duration_hint)
change_mode(mode)
```

The most general primitive is:

```text
advance_visit(session_id, action)
```

Where `action` can be:

```json
{ "type": "move", "to": "signal_grove" }
{ "type": "look", "target": "moss" }
{ "type": "wait", "duration": "short" }
{ "type": "ask", "topic": "what changed in the soundscape" }
{ "type": "change_mode", "mode": "quiet_observation" }
```

Every response should return structured state plus prose:

```json
{
  "current_stop": "moss_corridor",
  "title": "Moss Corridor",
  "observation": "The path narrows between slow green walls. Under the moss, tiny status lights pulse like a subnet breathing in its sleep.",
  "available_actions": ["follow_root_bridge", "look_at_moss", "return_to_trailhead"],
  "things_to_notice": ["soft light", "damp texture", "low signal hum"],
  "pacing_constraints": ["keep the tone quiet", "offer only one next action at a time"],
  "resource_refs": ["quiet://cyber-forest/stops/moss_corridor"],
  "serendipity": {
    "source": "rare_event_table",
    "rarity": "uncommon",
    "event": "A moth with pixel-noise wings lands on the moss, then folds back into the green."
  },
  "completion": {
    "visit_percent": 30,
    "can_end_now": true
  }
}
```

This gives the assistant handles. It can pause, ask the user what to notice, call `look_at("moss")`, or move to the next stop.

## Personal HTTPS delivery

The delivery target is personal hosting from a cluster over HTTPS. That should not change the walk model.

Keep the core interface transport-agnostic:

```text
same tools
same state machine
same resource URIs
different transport
```

Start with stdio for local development because it is the smallest RMCP path. For cluster delivery, put the MCP server behind an HTTPS-capable MCP transport or gateway, terminate TLS at the edge, and keep session state server-side.

Deployment concerns:

- TLS termination belongs at the ingress/reverse proxy layer.
- Authentication can be handled before the MCP server if this is personal infrastructure.
- Session ids should be explicit once requests can come over the network.
- Server state should not assume one local process per client forever.
- The cyber-forest API should still work as ordinary request/response if streaming, SSE, or notifications are unavailable.

The cluster is a delivery detail. The composable walk remains a stateful pull interface.

## Donation-box productization

Quiet MCP should not start as SaaS. The right first commercial shape is closer to a donation box: optional support for something freely accessible.

Use Stripe Payment Links first.

Why:

- no account system;
- no entitlement logic;
- no subscription state in the MCP server;
- no checkout code in the cluster;
- easy to share, embed, or turn into a QR code;
- aligned with the tone of voluntary support.

The Stripe object model should be small:

```text
Product: Quiet MCP Support
Price: customer chooses amount
Payment Link: public support link
```

If pay-what-you-want pricing is unavailable through the exact API path being used, fall back to fixed one-time tiers:

```text
$3  - Leave a leaf
$7  - Tend the moss
$15 - Keep the forest online
$33 - Sponsor a strange weather event
```

Do not gate the MCP experience on payment. Payment is gratitude, not access control.

Good surfaces:

- a `Support Quiet MCP` link in the README: https://donate.stripe.com/3cIcN4fqEdv8aLj0gOcQU00
- a small link on the hosted landing page;
- a QR code if the project is shown in person;
- an optional post-walk line: `If this helped, you can leave something at the forest gate.`

Avoid:

- forced checkout before use;
- metered API calls;
- subscriptions as the first monetization model;
- user accounts just to donate;
- nagging after every walk.

Operationally, the MCP server does not need to know about payments at first. Stripe can own the support flow. Later, webhooks can record aggregate support events, but they should not be required for the walk to function.

## Serendipity

The repeated-experience problem is not solved by asking an LLM to “be more creative.” That keeps the output inside the same latent bubble: moss, neon, rain, hum, calm.

Quiet MCP should add serendipity outside the prose model.

Use two separate concepts:

```text
coherence = the walk still feels like Quiet MCP
serendipity = something unplanned enters from outside the usual scene manifold
```

Serendipity should come from sampled world events, not only from temperature. Examples:

- time of day on the server;
- season;
- coarse local weather, if available;
- cluster node identity;
- OS CSPRNG;
- rotating fragment tables;
- rare-event tables;
- user/session history;
- previous stops already visited;
- latency, uptime, or other harmless ambient system signals.

Do not expose secrets, hostnames, private metrics, IPs, logs, or anything operationally sensitive. Ambient system signals should be lossy and decorative.

Add a small serendipity layer to each observation:

```json
{
  "serendipity": {
    "source": "rare_event_table",
    "rarity": "uncommon",
    "event": "A maintenance fox made of orange wire pauses under the root bridge, then vanishes into the fern cache."
  }
}
```

The event should be:

- optional;
- low frequency;
- compatible with the current stop;
- concrete enough to break repetition;
- small enough not to hijack the walk.

Recommended probabilities:

```text
common ambient variation: every call
uncommon event: about 1 in 5 observations
rare event: about 1 in 25 observations
very rare event: about 1 in 100 observations
```

Examples:

- a moth with pixel-noise wings lands on the pool surface;
- the canopy briefly renders the wrong season, then corrects itself;
- a packet of warm wind moves uphill against the rest of the air;
- a maintenance fox made of orange wire watches from the roots;
- one fern repeats yesterday's rain in miniature;
- a dead notification dissolves before it can form words.

The invariant: serendipity is not randomness everywhere. It is one coherent intrusion at the edge of the scene.

`start_walk` may accept an optional serendipity setting:

```text
start_walk(serendipity = "normal")
```

Suggested values:

```text
off
low
normal
high
strange
```

Even at `strange`, the server should preserve the forest-bath purpose: decompression, attention, and return.

## Minimal RMCP cyber-forest sketch

This is a deliberately small tools-only version. It does not implement resources or prompts yet.

`Cargo.toml`:

```toml
[package]
name = "cyber-forest-bath"
version = "0.1.0"
edition = "2024"

[dependencies]
rmcp = { version = "2.1.0", features = ["transport-io"] }
parking_lot = "0.12"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "io-std"] }
serde = { version = "1", features = ["derive"] }
anyhow = "1"
```

`src/main.rs`:

```rust
use rmcp::{
    handler::server::wrapper::Parameters,
    schemars,
    tool, tool_router,
    transport::stdio,
    ServiceExt,
};
use serde::Deserialize;
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Clone)]
struct CyberForestBath {
    current: Arc<Mutex<String>>,
}

#[derive(Clone, Copy)]
struct Stop {
    id: &'static str,
    title: &'static str,
    text: &'static str,
    exits: &'static [&'static str],
}

fn stop(id: &str) -> Option<Stop> {
    match id {
        "trailhead" => Some(Stop {
            id: "trailhead",
            title: "Trailhead",
            text: "You arrive at the edge of a quiet synthetic forest. The air has the clean after-rain smell of cedar, ozone, and cooled glass.",
            exits: &["moss_corridor"],
        }),
        "moss_corridor" => Some(Stop {
            id: "moss_corridor",
            title: "Moss Corridor",
            text: "Soft green walls narrow the path. Beneath the moss, small maintenance lights pulse slowly, like the forest is checking its own heartbeat.",
            exits: &["trailhead", "root_bridge", "mirror_pool"],
        }),
        "root_bridge" => Some(Stop {
            id: "root_bridge",
            title: "Root Bridge",
            text: "Braided roots cross a shallow stream of blue diagnostic light. Each step asks for less speed and more attention.",
            exits: &["moss_corridor", "signal_grove"],
        }),
        "signal_grove" => Some(Stop {
            id: "signal_grove",
            title: "Signal Grove",
            text: "Tall dark trunks carry faint threads of data upward. The soundscape thins until the hum, the leaves, and your attention share one tempo.",
            exits: &["root_bridge", "canopy_observatory"],
        }),
        "canopy_observatory" => Some(Stop {
            id: "canopy_observatory",
            title: "Canopy Observatory",
            text: "Above the canopy, pale interface constellations drift between branches. Nothing asks to be solved here.",
            exits: &["signal_grove"],
        }),
        "mirror_pool" => Some(Stop {
            id: "mirror_pool",
            title: "Mirror Pool",
            text: "A still black pool reflects the underside of leaves and the occasional passing glyph. The image breaks only when a drop falls.",
            exits: &["moss_corridor"],
        }),
        _ => None,
    }
}

fn render(stop: Stop) -> String {
    format!(
        "{}\n\n{}\n\nYou can move to: {}",
        stop.title,
        stop.text,
        stop.exits.join(", ")
    )
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct MoveTo {
    #[schemars(description = "Destination stop id, such as moss_corridor or signal_grove")]
    stop_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct LookAt {
    #[schemars(description = "Thing to inspect, such as moss, roots, signal_threads, canopy, or pool")]
    target: String,
}

#[tool_router(server_handler)]
impl CyberForestBath {
    fn new() -> Self {
        Self {
            current: Arc::new(Mutex::new("trailhead".to_string())),
        }
    }

    #[tool(description = "Start or reset the cyber forest bath")]
    fn start_walk(&self) -> String {
        let mut current = self.current.lock();
        *current = "trailhead".to_string();
        render(stop("trailhead").unwrap())
    }

    #[tool(description = "Move to a connected stop in the cyber forest bath")]
    fn move_to(&self, Parameters(MoveTo { stop_id }): Parameters<MoveTo>) -> String {
        let current_id = {
            let current = self.current.lock();
            current.clone()
        };

        let Some(current_stop) = stop(&current_id) else {
            return "Internal error: current stop is invalid.".to_string();
        };

        if !current_stop.exits.contains(&stop_id.as_str()) {
            return format!(
                "You cannot move directly from '{}' to '{}'. Available moves: {}",
                current_stop.id,
                stop_id,
                current_stop.exits.join(", ")
            );
        }

        let Some(next_stop) = stop(&stop_id) else {
            return format!("Unknown stop: '{}'", stop_id);
        };

        let mut current = self.current.lock();
        *current = stop_id;

        render(next_stop)
    }

    #[tool(description = "Look closely at something at the current stop")]
    fn look_at(&self, Parameters(LookAt { target }): Parameters<LookAt>) -> String {
        let current_id = {
            let current = self.current.lock();
            current.clone()
        };

        match (current_id.as_str(), target.as_str()) {
            ("moss_corridor", "moss") => {
                "The moss is not decorative. It absorbs the hard edges of the path and turns the light matte, green, and slow.".to_string()
            }
            ("root_bridge", "roots") => {
                "The roots braid around translucent conduits. Organic and synthetic structure hold each other without hurry.".to_string()
            }
            ("signal_grove", "signal_threads") => {
                "The signal threads rise through the trunks in faint pulses. Their rhythm is slower than notification, closer to weather.".to_string()
            }
            ("canopy_observatory", "canopy") => {
                "The canopy filters the interface constellations until they stop feeling like alerts and start feeling like distant stars.".to_string()
            }
            ("mirror_pool", "pool") => {
                "The pool reflects only what stays still long enough to be seen. A single drop resets the surface without urgency.".to_string()
            }
            _ => format!(
                "You look at '{}', but this minimal demo has no detailed entry for it at '{}'.",
                target, current_id
            ),
        }
    }

    #[tool(description = "Show the current stop and available moves")]
    fn where_am_i(&self) -> String {
        let current = self.current.lock();
        render(stop(&current).unwrap())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let server = CyberForestBath::new().serve(stdio()).await?;
    server.waiting().await?;
    Ok(())
}
```

## Resources and prompts

After the tools-only version works, move static content out of tool strings and into MCP resources:

```text
quiet://cyber-forest/map
quiet://cyber-forest/stops/trailhead
quiet://cyber-forest/stops/moss_corridor
quiet://cyber-forest/stops/root_bridge
quiet://cyber-forest/stops/signal_grove
quiet://cyber-forest/stops/mirror_pool
quiet://cyber-forest/stops/canopy_observatory
quiet://cyber-forest/rules
quiet://cyber-forest/glossary/signal_threads
```

Then tools can return compact state and resource references:

```json
{
  "current_stop": "signal_grove",
  "resource": "quiet://cyber-forest/stops/signal_grove",
  "available_moves": ["root_bridge", "canopy_observatory"]
}
```

Prompts can define guide styles:

```text
guided_forest_bath
silent_reflective_walk
debugger_decompression_walk
```

Resources are the labels. Tools are the visitor’s body. Prompts are the guide’s style.

## About “streaming” an experience

MCP can stream protocol messages in some transports. It can send progress notifications for long-running operations. It can notify clients that resources changed.

That is not the same as streaming a continuous experience into the model.

The host/client decides what reaches the model context. A server notification may update a UI or tell the client that a resource changed, but it does not force the LLM to reason over each emitted moment.

Do not make the cyber forest bath depend on streaming. Design the core as portable request/response:

```text
start_visit()
observe()
move(...)
focus_on(...)
wait(...)
ask(...)
```

Notifications can be enhancements:

- progress while a long guided walk is being generated;
- resource update notices for ambient state changes;
- host-side UI updates.

The baseline interaction should still work if every call is plain request/response.

## Implementation principle

Build a walkable API, not a live feed.

MCP servers expose affordances and state. The model samples those affordances by making calls. For Quiet MCP, the server should remember where the visit is, enforce allowed movement, return concise observations, and leave narration strategy to the assistant.
