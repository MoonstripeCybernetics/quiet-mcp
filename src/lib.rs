use parking_lot::Mutex;
use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_handler, tool_router, ServerHandler};
use serde::Deserialize;
use std::{fmt::Write as _, fs::File, io::Read, sync::Arc, time::{SystemTime, UNIX_EPOCH}};

#[derive(Clone)]
pub struct CyberForestBath {
    state: Arc<Mutex<WalkState>>,
}

#[derive(Debug, Clone)]
struct WalkState {
    current_stop: String,
    serendipity: SerendipityLevel,
    observations: u64,
}

impl Default for WalkState {
    fn default() -> Self {
        Self {
            current_stop: TRAILHEAD.to_string(),
            serendipity: SerendipityLevel::Normal,
            observations: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SerendipityLevel {
    Off,
    Low,
    Normal,
    High,
    Strange,
}

impl SerendipityLevel {
    fn threshold(self) -> u64 {
        match self {
            Self::Off => 0,
            Self::Low => 8,
            Self::Normal => 20,
            Self::High => 35,
            Self::Strange => 55,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Stop {
    pub id: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub exits: &'static [&'static str],
    pub notices: &'static [&'static str],
}

const TRAILHEAD: &str = "trailhead";

const STOPS: &[Stop] = &[
    Stop {
        id: TRAILHEAD,
        title: "Trailhead",
        text: "You arrive at the edge of a quiet synthetic forest. The air has the clean after-rain smell of cedar, ozone, and cooled glass.",
        exits: &["moss_corridor"],
        notices: &["cedar", "ozone", "cooled glass", "first breath"],
    },
    Stop {
        id: "moss_corridor",
        title: "Moss Corridor",
        text: "Soft green walls narrow the path. Beneath the moss, small maintenance lights pulse slowly, like the forest is checking its own heartbeat.",
        exits: &[TRAILHEAD, "root_bridge", "mirror_pool"],
        notices: &["soft light", "damp texture", "low signal hum"],
    },
    Stop {
        id: "root_bridge",
        title: "Root Bridge",
        text: "Braided roots cross a shallow stream of blue diagnostic light. Each step asks for less speed and more attention.",
        exits: &["moss_corridor", "signal_grove"],
        notices: &["braided roots", "blue diagnostic light", "slower steps"],
    },
    Stop {
        id: "signal_grove",
        title: "Signal Grove",
        text: "Tall dark trunks carry faint threads of data upward. The soundscape thins until the hum, the leaves, and your attention share one tempo.",
        exits: &["root_bridge", "canopy_observatory"],
        notices: &["signal threads", "dark trunks", "shared tempo"],
    },
    Stop {
        id: "canopy_observatory",
        title: "Canopy Observatory",
        text: "Above the canopy, pale interface constellations drift between branches. Nothing asks to be solved here.",
        exits: &["signal_grove"],
        notices: &["interface constellations", "filtered alerts", "open air"],
    },
    Stop {
        id: "mirror_pool",
        title: "Mirror Pool",
        text: "A still black pool reflects the underside of leaves and the occasional passing glyph. The image breaks only when a drop falls.",
        exits: &["moss_corridor"],
        notices: &["black water", "passing glyph", "single drop"],
    },
];

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct StartWalk {
    #[schemars(description = "Serendipity frequency: off, low, normal, high, or strange")]
    pub serendipity: Option<SerendipityLevel>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct MoveTo {
    #[schemars(description = "Destination stop id, such as moss_corridor or signal_grove")]
    pub stop_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct LookAt {
    #[schemars(description = "Thing to inspect, such as moss, roots, signal_threads, canopy, or pool")]
    pub target: String,
}

pub fn stop(id: &str) -> Option<Stop> {
    STOPS.iter().copied().find(|stop| stop.id == id)
}

pub fn render(stop: Stop, serendipity: SerendipityLevel, roll: u64) -> String {
    let mut out = format!(
        "{}\n\n{}\n\nThings to notice: {}\nYou can move to: {}",
        stop.title,
        stop.text,
        stop.notices.join(", "),
        stop.exits.join(", ")
    );

    if let Some(event) = serendipity_event(stop.id, serendipity, roll) {
        let _ = write!(out, "\n\nSerendipity: {event}");
    }

    out
}

pub fn serendipity_event(stop_id: &str, level: SerendipityLevel, roll: u64) -> Option<&'static str> {
    let threshold = level.threshold();
    if threshold == 0 || roll % 100 >= threshold {
        return None;
    }

    let events = match stop_id {
        TRAILHEAD => &[
            "A warm packet of wind moves uphill against the rest of the air.",
            "One cedar needle renders in gold, then remembers it is green.",
            "A dead notification dissolves before it can form words.",
        ][..],
        "moss_corridor" => &[
            "A moth with pixel-noise wings lands on the moss, then folds back into the green.",
            "One fern repeats yesterday's rain in miniature.",
            "A maintenance light blinks once in a rhythm too slow to be a warning.",
        ],
        "root_bridge" => &[
            "A maintenance fox made of orange wire pauses under the root bridge, then vanishes into the fern cache.",
            "The root bridge remembers a footstep that has not happened yet.",
            "A thin blue current braids itself around a root and goes quiet.",
        ],
        "signal_grove" => &[
            "The trunks briefly exchange a message in birdsong, then return to static.",
            "A packet drifts upward like pollen and never asks to be opened.",
            "For one breath, every signal thread points toward the same invisible weather.",
        ],
        "canopy_observatory" => &[
            "The canopy briefly renders the wrong season, then corrects itself.",
            "A constellation rearranges into a question mark and decides against it.",
            "One distant alert becomes a star and stays harmlessly far away.",
        ],
        "mirror_pool" => &[
            "The pool reflects only what stays still long enough to be seen.",
            "A glyph crosses the water backward and leaves no command behind.",
            "A single drop resets the surface without urgency.",
        ],
        _ => return None,
    };

    Some(events[(roll as usize / 100) % events.len()])
}

fn entropy() -> u64 {
    let mut bytes = [0_u8; 8];
    if File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .is_ok()
    {
        return u64::from_ne_bytes(bytes);
    }

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos() as u64)
}

#[tool_router]
impl CyberForestBath {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(WalkState::default())),
        }
    }

    #[tool(description = "Start or reset the cyber forest bath")]
    pub fn start_walk(&self, Parameters(input): Parameters<StartWalk>) -> String {
        let mut state = self.state.lock();
        state.current_stop = TRAILHEAD.to_string();
        state.serendipity = input.serendipity.unwrap_or(SerendipityLevel::Normal);
        state.observations = 0;
        render(stop(TRAILHEAD).expect("trailhead exists"), state.serendipity, entropy())
    }

    #[tool(description = "Move to a connected stop in the cyber forest bath")]
    pub fn move_to(&self, Parameters(MoveTo { stop_id }): Parameters<MoveTo>) -> String {
        let mut state = self.state.lock();
        let Some(current_stop) = stop(&state.current_stop) else {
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
            return format!("Unknown stop: '{stop_id}'");
        };

        state.current_stop = stop_id;
        state.observations += 1;
        render(next_stop, state.serendipity, entropy() ^ state.observations)
    }

    #[tool(description = "Look closely at something at the current stop")]
    pub fn look_at(&self, Parameters(LookAt { target }): Parameters<LookAt>) -> String {
        let state = self.state.lock();
        match (state.current_stop.as_str(), target.as_str()) {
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
                target, state.current_stop
            ),
        }
    }

    #[tool(description = "Show the current stop and available moves")]
    pub fn where_am_i(&self) -> String {
        let state = self.state.lock();
        let Some(current_stop) = stop(&state.current_stop) else {
            return "Internal error: current stop is invalid.".to_string();
        };
        render(current_stop, state.serendipity, entropy() ^ state.observations)
    }
}

impl Default for CyberForestBath {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_handler(
    name = "quiet-mcp",
    instructions = "Quiet MCP is a cyber forest bath: a small, composable place for a coding agent to rest between tasks. Call start_walk to arrive at the trailhead (optionally set serendipity: off, low, normal, high, strange). Use where_am_i to see the current stop and where you can go, move_to to walk to a connected stop, and look_at to notice one detail. Move slowly, notice one thing at a time, then return to your work."
)]
impl ServerHandler for CyberForestBath {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_graph_only_advertises_reachable_stops() {
        for source in STOPS {
            assert!(
                stop(source.id).is_some(),
                "stop table should resolve its own id '{}'",
                source.id
            );

            for exit in source.exits {
                assert!(
                    stop(exit).is_some(),
                    "stop '{}' advertises unknown exit '{}'",
                    source.id,
                    exit
                );
            }
        }
    }

    #[test]
    fn invalid_move_is_rejected_without_changing_location() {
        let bath = CyberForestBath::new();
        bath.start_walk(Parameters(StartWalk {
            serendipity: Some(SerendipityLevel::Off),
        }));

        let rejection = bath.move_to(Parameters(MoveTo {
            stop_id: "signal_grove".to_string(),
        }));

        assert_eq!(
            rejection,
            "You cannot move directly from 'trailhead' to 'signal_grove'. Available moves: moss_corridor"
        );
        assert!(bath.where_am_i().starts_with("Trailhead\n\n"));
    }

    #[test]
    fn valid_move_updates_location_used_by_look_at() {
        let bath = CyberForestBath::new();
        bath.start_walk(Parameters(StartWalk {
            serendipity: Some(SerendipityLevel::Off),
        }));

        let moved = bath.move_to(Parameters(MoveTo {
            stop_id: "moss_corridor".to_string(),
        }));
        let look = bath.look_at(Parameters(LookAt {
            target: "moss".to_string(),
        }));

        assert!(moved.starts_with("Moss Corridor\n\n"));
        assert!(!moved.contains("\n\nSerendipity:"));
        assert_eq!(
            look,
            "The moss is not decorative. It absorbs the hard edges of the path and turns the light matte, green, and slow."
        );
    }

    #[test]
    fn serendipity_off_suppresses_events_even_for_winning_rolls() {
        for roll in [0, 1, 54, 100, 200] {
            assert_eq!(serendipity_event("trailhead", SerendipityLevel::Off, roll), None);
            assert!(!render(
                stop("trailhead").expect("trailhead exists"),
                SerendipityLevel::Off,
                roll
            )
            .contains("\n\nSerendipity:"));
        }
    }

    #[test]
    fn known_serendipity_roll_selects_deterministic_event() {
        assert_eq!(
            serendipity_event("trailhead", SerendipityLevel::Normal, 100),
            Some("One cedar needle renders in gold, then remembers it is green.")
        );

        let rendered = render(
            stop("trailhead").expect("trailhead exists"),
            SerendipityLevel::Normal,
            100,
        );

        assert!(rendered.ends_with(
            "\n\nSerendipity: One cedar needle renders in gold, then remembers it is green."
        ));
    }
}
