// SPDX-License-Identifier: AGPL-3.0-only

use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use corvus_bridge::model_probe::verify_registered_local;
use corvus_bridge::{read_prompt, write_event, Event};
use corvus_chat::{ChatError, Conversation, Failure, StreamEvent, TurnStatus};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_llama::{LocalModel, LocalOptions, PreparedLocal};
use corvus_memory::CatalogStore;
use corvus_router::{ExecutionMode, RoutingRequest};

const MODEL_ID: &str = "gguf:configured";
const CONTEXT_TOKENS: u32 = 512;

fn generate_configured(
    path: &Path,
    prompt: &str,
    output: &mut (impl Write + Send),
) -> Event<'static> {
    let Ok(local) = LocalModel::new(MODEL_ID, path) else {
        return Event::Error;
    };
    let model = Model {
        id: MODEL_ID.into(),
        location: ExecutionLocation::Device,
        capabilities: vec![Capability::Text],
        max_context_tokens: CONTEXT_TOKENS,
        available: true,
    };
    generate(&model, &local, prompt, output)
}

fn generate(
    model: &Model,
    local: &LocalModel,
    prompt: &str,
    output: &mut (impl Write + Send),
) -> Event<'static> {
    let permission = RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: CONTEXT_TOKENS,
        manual_model_id: Some(&model.id),
    };
    let options = LocalOptions {
        context_tokens: CONTEXT_TOKENS,
        max_new_tokens: 64,
        threads: 2,
    };
    let mut conversation = Conversation::new();
    let Ok(generation) = conversation.start(prompt, std::slice::from_ref(model), &permission)
    else {
        return Event::Error;
    };
    let Ok(prepared) = PreparedLocal::new(&conversation, &generation, &permission, local, options)
    else {
        return Event::Error;
    };
    let result = prepared.execute(|id, event| {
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

fn generate_registered(
    database: &Path,
    directory: &Path,
    id: &str,
    prompt: &str,
    output: &mut (impl Write + Send),
) -> Event<'static> {
    let Ok(store) = CatalogStore::open(database) else {
        return Event::Error;
    };
    let Ok(verified) = verify_registered_local(&store, directory, id) else {
        return Event::Error;
    };
    generate(verified.model(), verified.local_model(), prompt, output)
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let mut output = BufWriter::new(io::stdout());
    let terminal = match read_prompt(io::stdin().lock()) {
        Ok(prompt) => match (
            arguments.next(),
            arguments.next(),
            arguments.next(),
            arguments.next(),
            arguments.next(),
        ) {
            (Some(path), None, None, None, None) => {
                generate_configured(Path::new(&path), &prompt, &mut output)
            }
            (Some(flag), Some(database), Some(directory), Some(id), None)
                if flag == "--registered" =>
            {
                match id.to_str() {
                    Some(id) if id.len() <= 135 => generate_registered(
                        Path::new(&database),
                        Path::new(&directory),
                        id,
                        &prompt,
                        &mut output,
                    ),
                    _ => Event::Error,
                }
            }
            _ => Event::Error,
        },
        Err(_) => Event::Error,
    };
    match write_event(&mut output, terminal) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
