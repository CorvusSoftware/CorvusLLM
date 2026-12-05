// SPDX-License-Identifier: AGPL-3.0-only

enum EngineEventType { delta, done, limit, error }

class EngineEvent {
  const EngineEvent(this.type, [this.text = '']);

  final EngineEventType type;
  final String text;
}

/// One generation. Cancelling the subscription must stop its worker.
abstract interface class ChatEngine {
  Stream<EngineEvent> generate(String prompt);
}

abstract interface class LocalEngine implements ChatEngine {}

enum CloudProvider { openai, mistral, anthropic, gemini, deepseek, xai, openrouter }

typedef CloudEngineFactory = ChatEngine Function(
    CloudProvider provider, String model, String key);

/// Optional model identity for archive provenance. No credentials.
abstract interface class IdentifiedEngine {
  String get modelId;
}
