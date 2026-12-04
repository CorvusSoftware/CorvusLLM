// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';
import 'dart:io';

import 'local_engine.dart';
import 'local_protocol.dart';
import 'process_transport.dart';

/// Explicit developer configuration of a trusted executable; no key in env.
CloudEngineFactory? configuredCloudEngine() {
  if (!Platform.isLinux) return null;
  final runner = Platform.environment['CORVUS_CLOUD_RUNNER'];
  if (runner == null || !runner.startsWith('/') || !File(runner).existsSync()) {
    return null;
  }
  return (model, key) => _CloudProcessEngine(runner, model, key);
}

class _CloudProcessEngine implements ChatEngine, IdentifiedEngine {
  _CloudProcessEngine(this._runner, this._model, this._key);

  final String _runner;
  final String _model;
  String? _key;

  @override
  String get modelId => 'openai:$_model';

  @override
  Stream<EngineEvent> generate(String prompt) {
    final key = _key;
    _key = null;
    if (key == null || !validCloudInput(_model, key) ||
        prompt.trim().isEmpty || utf8.encode(prompt).length > maxPromptBytes) {
      return Stream.value(const EngineEvent(EngineEventType.error));
    }
    final input = utf8.encode(jsonEncode({
      'v': 1,
      'mode': 'cloud',
      'consent': true,
      'model': _model,
      'key': key,
      'prompt': prompt,
    }));
    return ProcessRun(_runner, const [], const {}, input).events;
  }
}
