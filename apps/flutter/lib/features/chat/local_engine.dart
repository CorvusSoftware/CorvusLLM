// SPDX-License-Identifier: AGPL-3.0-only

enum EngineEventType { delta, done, limit, error }

class EngineEvent {
  const EngineEvent(this.type, [this.text = '']);

  final EngineEventType type;
  final String text;
}

/// One local generation. Cancelling the subscription must stop its worker.
abstract interface class LocalEngine {
  Stream<EngineEvent> generate(String prompt);
}
