// SPDX-License-Identifier: AGPL-3.0-only

use corvus_domain::model::{Capability, Model};
use corvus_router::{select_model, RoutingError, RoutingRequest};

use crate::{Failure, Generation, Turn, TurnStatus};

pub const MAX_INPUT_BYTES: usize = 64 * 1024;
pub const MAX_OUTPUT_BYTES: usize = 256 * 1024;
pub const MAX_TURNS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatError {
    Busy,
    EmptyInput,
    InputLimit,
    HistoryLimit,
    TextCapabilityRequired,
    Routing(RoutingError),
    StaleGeneration,
    OutputLimit,
}

/// Events contain valid UTF-8 fragments; adapters must decode bytes first.
pub enum StreamEvent<'a> {
    Delta(&'a str),
    Finished,
    Failed(Failure),
}

/// Single-owner state machine. External runtimes serialize event delivery.
#[derive(Default)]
pub struct Conversation {
    turns: Vec<Turn>,
}

impl Conversation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn turns(&self) -> &[Turn] {
        &self.turns
    }

    /// Returns only the active turn owned by this exact generation.
    pub fn active_turn(&self, generation: &Generation) -> Result<&Turn, ChatError> {
        self.turns
            .last()
            .filter(|turn| turn.is_active(generation))
            .ok_or(ChatError::StaleGeneration)
    }

    /// Selects an eligible model before retaining any conversation content.
    pub fn start(
        &mut self,
        user: &str,
        catalog: &[Model],
        request: &RoutingRequest<'_>,
    ) -> Result<Generation, ChatError> {
        if self.is_streaming() {
            return Err(ChatError::Busy);
        }
        if user.len() > MAX_INPUT_BYTES {
            return Err(ChatError::InputLimit);
        }
        if user.trim().is_empty() {
            return Err(ChatError::EmptyInput);
        }
        if self.turns.len() >= MAX_TURNS {
            return Err(ChatError::HistoryLimit);
        }
        if !request.required_capabilities.contains(&Capability::Text) {
            return Err(ChatError::TextCapabilityRequired);
        }

        let selection = select_model(catalog, request).map_err(ChatError::Routing)?;
        let generation = Generation::new(self.turns.len() as u64 + 1);
        self.turns.push(Turn {
            generation: generation.clone(),
            user: user.to_owned(),
            assistant: String::new(),
            model_id: selection.model.id.clone(),
            location: selection.model.location,
            status: TurnStatus::Streaming,
        });
        Ok(generation)
    }

    pub fn apply(
        &mut self,
        generation: &Generation,
        event: StreamEvent<'_>,
    ) -> Result<(), ChatError> {
        let turn = self.active_mut(generation)?;
        match event {
            StreamEvent::Delta(delta) => {
                if delta.len() > MAX_OUTPUT_BYTES - turn.assistant.len() {
                    turn.generation.request_stop();
                    turn.status = TurnStatus::Failed(Failure::OutputLimit);
                    return Err(ChatError::OutputLimit);
                }
                turn.assistant.push_str(delta);
            }
            StreamEvent::Finished => {
                turn.generation.request_stop();
                turn.status = TurnStatus::Completed;
            }
            StreamEvent::Failed(failure) => {
                turn.generation.request_stop();
                turn.status = TurnStatus::Failed(failure);
            }
        }
        Ok(())
    }

    pub fn cancel(&mut self, generation: &Generation) -> Result<(), ChatError> {
        let turn = self.active_mut(generation)?;
        turn.generation.request_stop();
        turn.status = TurnStatus::Cancelled;
        Ok(())
    }

    pub fn is_streaming(&self) -> bool {
        self.turns
            .last()
            .is_some_and(|turn| turn.status == TurnStatus::Streaming)
    }

    fn active_mut(&mut self, generation: &Generation) -> Result<&mut Turn, ChatError> {
        self.turns
            .last_mut()
            .filter(|turn| turn.is_active(generation))
            .ok_or(ChatError::StaleGeneration)
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        if let Some(turn) = self.turns.last() {
            if turn.status == TurnStatus::Streaming {
                turn.generation.request_stop();
            }
        }
    }
}
