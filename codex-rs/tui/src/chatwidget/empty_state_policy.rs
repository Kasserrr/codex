//! Gate decoration on startup-only live content and an ordinary, locally editable composer.
//! Content eligibility is latched off independently of temporary view ownership.

use super::*;
use crate::empty_state::ComposerState;
use crate::empty_state::is_startup_cell;

impl ChatWidget {
    pub(crate) fn welcome_models(&self) -> Option<&[ModelPreset]> {
        let catalog = &self.model_catalog;
        (self.model_popup_request_id.is_none()
            && catalog.provider() == Some(self.config.model_provider_id.as_str())
            && !catalog.provider_may_have_changed())
        .then(|| catalog.models())
    }

    /// Replaying history ends the blank screen and leaves the resumed-thread offer available.
    pub(super) fn dismiss_turn_welcome(&mut self, replay_kind: Option<ReplayKind>) {
        if replay_kind.is_none()
            && let Some(welcome) = &mut self.model_welcome
        {
            welcome.dismiss();
        }
        self.dismiss_empty_state();
    }

    pub(crate) fn on_history_cell_inserted(&mut self, cell: &dyn HistoryCell) {
        if is_startup_cell(cell) {
            return;
        }
        // Model and usage warnings can arrive before the first submission.
        // End the first screen but keep the suggested commands available.
        if cell.as_any().is::<history_cell::WarningHistoryCell>() {
            self.first_screen_eligible.set(false);
        } else {
            self.dismiss_empty_state();
        }
    }

    pub(super) fn dismiss_empty_state(&mut self) {
        self.first_screen_eligible.set(false);
        self.dismiss_getting_started();
    }

    pub(super) fn dismiss_getting_started(&mut self) {
        if self.transcript.getting_started.take().is_some() {
            self.bump_active_cell_revision();
            self.request_redraw();
        }
    }

    pub(crate) fn empty_state_composer(&self) -> Option<ComposerState> {
        let startup_only = self
            .transcript
            .active_cell
            .as_deref()
            .into_iter()
            .all(is_startup_cell);
        if !startup_only
            || self.is_user_turn_pending_or_running()
            || self.initial_user_message.is_some()
        {
            self.first_screen_eligible.set(false);
        }
        match self.external_editor_state {
            ExternalEditorState::Requested | ExternalEditorState::Active => None,
            ExternalEditorState::Closed
                if !self.is_read_only_view() && !self.has_provider_error() =>
            {
                self.bottom_pane.empty_state_composer()
            }
            ExternalEditorState::Closed => None,
        }
    }
}
