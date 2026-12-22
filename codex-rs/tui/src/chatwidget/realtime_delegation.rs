//! Display rules for turns that a realtime voice session delegated to this thread.
//!
//! Another client can run that session against the same thread. Its handoff prompt is shown as
//! the spoken request, and the delegated agent's reasoning and commentary stay private.

use super::ChatWidget;
use codex_app_server_protocol::ThreadItemPayload;
use codex_app_server_protocol::UserInput;
use codex_protocol::models::MessagePhase;
use std::collections::HashSet;
use std::collections::VecDeque;

const MAX_RETAINED_DELEGATED_REASONING_TURNS: usize = 16;

#[derive(Default)]
pub(super) struct DelegatedTurns {
    reasoning_turns: VecDeque<String>,
    // Reasoning that started before a handoff steered its turn stays visible.
    typed_items: HashSet<(String, String)>,
}

pub(crate) fn realtime_delegation_input(items: &[UserInput]) -> Option<&str> {
    let [
        UserInput::Text {
            text,
            text_elements,
        },
    ] = items
    else {
        return None;
    };
    if !text_elements.is_empty() {
        return None;
    }
    let body = text
        .trim()
        .strip_prefix("<realtime_delegation>")
        .and_then(|body| body.strip_suffix("</realtime_delegation>"))?;
    let (_, input) = body.split_once("<input>")?;
    input.split_once("</input>").map(|(input, _)| input)
}

pub(crate) fn is_private_realtime_agent_item(item: &ThreadItemPayload) -> bool {
    if matches!(item, ThreadItemPayload::Reasoning { .. }) {
        return true;
    }
    let ThreadItemPayload::AgentMessage { text, phase, .. } = item else {
        return false;
    };
    let text = text.trim_start();
    matches!(phase, Some(MessagePhase::Commentary))
        || (!matches!(phase, Some(MessagePhase::FinalAnswer))
            && (text.starts_with("[ANALYSIS]") || text.starts_with("[COMMENTARY]")))
}

pub(super) fn realtime_delegation_display_text(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

impl ChatWidget {
    pub(crate) fn remember_typed_reasoning_item(&mut self, turn_id: String, item_id: &str) {
        self.delegated_turns
            .typed_items
            .insert((turn_id, item_id.to_owned()));
    }

    pub(crate) fn remember_realtime_delegated_reasoning_turn(&mut self, turn_id: &str) {
        if turn_id.len() > 512
            || self
                .delegated_turns
                .reasoning_turns
                .iter()
                .any(|saved| saved == turn_id)
        {
            return;
        }
        self.delegated_turns
            .reasoning_turns
            .push_back(turn_id.to_string());
        if self.delegated_turns.reasoning_turns.len() > MAX_RETAINED_DELEGATED_REASONING_TURNS {
            self.delegated_turns.reasoning_turns.pop_front();
        }
    }

    pub(super) fn is_realtime_delegated_reasoning_turn(&self, turn_id: &str) -> bool {
        self.delegated_turns
            .reasoning_turns
            .iter()
            .any(|saved| saved == turn_id)
    }

    pub(super) fn is_realtime_delegated_reasoning_item(
        &self,
        turn_id: &str,
        item_id: &str,
    ) -> bool {
        self.is_realtime_delegated_reasoning_turn(turn_id)
            && !self.is_typed_reasoning_item(turn_id, item_id)
    }

    pub(super) fn is_typed_reasoning_item(&self, turn_id: &str, item_id: &str) -> bool {
        self.delegated_turns
            .typed_items
            .contains(&(turn_id.to_string(), item_id.to_string()))
    }

    pub(super) fn forget_realtime_delegated_turn(&mut self, turn_id: &str) {
        self.delegated_turns
            .reasoning_turns
            .retain(|saved| saved != turn_id);
        self.delegated_turns
            .typed_items
            .retain(|(item_turn_id, _)| item_turn_id != turn_id);
    }

    /// Typed-item marks belong to one attached thread; delegated turns outlive the switch.
    pub(super) fn reset_delegated_turn_items(&mut self) {
        self.delegated_turns.typed_items.clear();
    }
}
