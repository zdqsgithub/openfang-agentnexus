//! Fly.io sticky-routing helpers for machine-local agent state.
//!
//! OpenFang's in-process agent registry is machine-local. When AgentNexus runs
//! multiple Fly Machines, clients need to pin follow-up requests for a spawned
//! agent to the Machine that created it. These helpers expose that owner Machine
//! ID only when explicitly enabled.

use axum::http::{HeaderMap, HeaderValue};

pub const MACHINE_ID_HEADER: &str = "x-openfang-machine-id";
pub const AGENT_OWNER_MACHINE_HEADER: &str = "x-openfang-agent-owner-machine";

/// Add sticky-routing response headers when `OPENFANG_STICKY_ROUTING` is enabled.
pub fn insert_machine_headers(headers: &mut HeaderMap) {
    let Some(machine_id) = current_machine_id() else {
        return;
    };

    let Ok(value) = HeaderValue::from_str(&machine_id) else {
        return;
    };

    headers.insert(MACHINE_ID_HEADER, value.clone());
    headers.insert(AGENT_OWNER_MACHINE_HEADER, value);
}

fn current_machine_id() -> Option<String> {
    machine_id_from_values(
        std::env::var("OPENFANG_STICKY_ROUTING").ok().as_deref(),
        std::env::var("FLY_MACHINE_ID")
            .ok()
            .or_else(|| std::env::var("OPENFANG_MACHINE_ID").ok())
            .as_deref(),
    )
}

fn machine_id_from_values(
    sticky_routing: Option<&str>,
    machine_id: Option<&str>,
) -> Option<String> {
    let enabled = sticky_routing
        .map(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on" | "fly"
            )
        })
        .unwrap_or(false);
    if !enabled {
        return None;
    }

    let machine_id = machine_id?.trim();
    if machine_id.is_empty() || machine_id.len() > 64 {
        return None;
    }
    if !machine_id
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return None;
    }

    Some(machine_id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machine_id_requires_sticky_routing_flag() {
        assert_eq!(
            machine_id_from_values(Some("fly"), Some("machine-123")).as_deref(),
            Some("machine-123")
        );
        assert!(machine_id_from_values(Some("0"), Some("machine-123")).is_none());
        assert!(machine_id_from_values(None, Some("machine-123")).is_none());
    }

    #[test]
    fn machine_id_rejects_invalid_header_values() {
        assert!(machine_id_from_values(Some("fly"), Some("machine 123")).is_none());
        assert!(machine_id_from_values(Some("fly"), Some("machine:123")).is_none());
        assert!(machine_id_from_values(Some("fly"), Some("")).is_none());
    }
}
