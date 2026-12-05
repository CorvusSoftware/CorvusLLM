// SPDX-License-Identifier: AGPL-3.0-only

use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use corvus_bridge::cloud::{read_cloud_request_with_vault, CloudRequest};
use corvus_bridge::{write_event, Event};
use corvus_chat::{ChatError, Conversation, Failure, StreamEvent, TurnStatus};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_providers::openai::PreparedRequest;
use corvus_router::{ExecutionMode, RoutingRequest};
use corvus_security::{CredentialVault, Provider, SystemVault};

fn generate(request: &CloudRequest, output: &mut impl Write) -> Event<'static> {
    let model_id = format!("{}:{}", request.provider().id(), request.model());
    // Request ceiling only; actual provider context compatibility is not verified.
    let catalog = [Model {
        id: model_id.clone(),
        location: ExecutionLocation::Remote,
        capabilities: vec![Capability::Text],
        max_context_tokens: 4096,
        available: true,
    }];
    let permission = RoutingRequest {
        mode: ExecutionMode::Cloud,
        allowed_remote_models: &[model_id.as_str()],
        required_capabilities: &[Capability::Text],
        context_tokens: 4096,
        manual_model_id: Some(model_id.as_str()),
    };
    let mut conversation = Conversation::new();
    let Ok(generation) = conversation.start(request.prompt(), &catalog, &permission) else {
        return Event::Error;
    };
    let prepared = match request.provider() {
        Provider::OpenAi => PreparedRequest::new(&conversation, &generation, &permission),
        Provider::Mistral => PreparedRequest::new_mistral(&conversation, &generation, &permission),
        Provider::Gemini => PreparedRequest::new_gemini(&conversation, &generation, &permission),
        Provider::DeepSeek => {
            PreparedRequest::new_deepseek(&conversation, &generation, &permission)
        }
        Provider::Xai => PreparedRequest::new_xai(&conversation, &generation, &permission),
        Provider::OpenRouter => {
            PreparedRequest::new_openrouter(&conversation, &generation, &permission)
        }
        Provider::Anthropic => {
            PreparedRequest::new_anthropic(&conversation, &generation, &permission)
        }
    };
    let Ok(prepared) = prepared else {
        return Event::Error;
    };
    let result = prepared.execute(request.credential(), |id, event| {
        if let StreamEvent::Delta(text) = event {
            conversation.apply(id, StreamEvent::Delta(text))?;
            write_event(output, Event::Delta(text)).map_err(|_| ChatError::StaleGeneration)
        } else {
            conversation.apply(id, event)
        }
    });
    match conversation.turns().last().map(|turn| turn.status()) {
        Some(TurnStatus::Completed) if result.is_ok() => Event::Done,
        Some(TurnStatus::Failed(Failure::OutputLimit)) => Event::Limit,
        _ => Event::Error,
    }
}

fn main() -> ExitCode {
    let mut output = BufWriter::new(io::stdout());
    let terminal = if std::env::args_os().len() == 1 {
        match read_cloud_request_with_vault(io::stdin().lock(), |provider| {
            SystemVault.load(provider)
        }) {
            Ok(request) => generate(&request, &mut output),
            Err(_) => Event::Error,
        }
    } else {
        Event::Error
    };
    match write_event(&mut output, terminal) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
