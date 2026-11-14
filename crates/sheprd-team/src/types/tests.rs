//! Pins the wire spellings of the shared record types: the control socket
//! sends one JSON line each way, so a serde word here is a wire contract.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;

#[test]
fn task_states_spell_as_the_store_persists_them() {
    for (state, word) in [
        (TaskState::Open, "open"),
        (TaskState::InProgress, "in_progress"),
        (TaskState::Blocked, "blocked"),
        (TaskState::Done, "done"),
        (TaskState::Cancelled, "cancelled"),
    ] {
        assert_eq!(TaskState::parse(word), Some(state), "parse {word}");
        assert_eq!(state.as_str(), word, "as_str {word}");
        let json = serde_json::to_string(&state).expect("serialize");
        assert_eq!(json, format!(r#""{word}""#), "serde {word}");
        let parsed: TaskState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, state);
    }
    assert_eq!(TaskState::parse("unknown"), None);
}

#[test]
fn confidence_levels_spell_as_the_store_persists_them() {
    for (level, word) in [
        (ConfidenceLevel::Low, "low"),
        (ConfidenceLevel::Medium, "medium"),
        (ConfidenceLevel::High, "high"),
    ] {
        assert_eq!(ConfidenceLevel::parse(word), Some(level), "parse {word}");
        assert_eq!(level.as_str(), word, "as_str {word}");
        let json = serde_json::to_string(&level).expect("serialize");
        assert_eq!(json, format!(r#""{word}""#), "serde {word}");
        let parsed: ConfidenceLevel = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, level);
    }
    assert_eq!(ConfidenceLevel::parse("unknown"), None);
}

#[test]
fn delivery_states_keep_their_wire_words() {
    for word in ["not_mentioned", "pending", "acknowledged"] {
        let state: DeliveryState = serde_json::from_str(&format!(r#""{word}""#)).expect("word");
        assert_eq!(
            serde_json::to_string(&state).expect("serialize"),
            format!(r#""{word}""#)
        );
    }
}

#[test]
fn a_member_round_trips_through_json() {
    let member = Member {
        member_id: "m1".to_owned(),
        display_name: "zcode3".to_owned(),
        target: SessionTarget {
            host: "local".to_owned(),
            session: "sess_1".to_owned(),
            workspace: Some("w22".to_owned()),
            pane: Some("w22:pP".to_owned()),
        },
    };
    let text = serde_json::to_string(&member).expect("serialize");
    let parsed: Member = serde_json::from_str(&text).expect("deserialize");
    assert_eq!(parsed, member);
}
