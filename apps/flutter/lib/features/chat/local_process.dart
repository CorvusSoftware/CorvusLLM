// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';
import 'dart:io';

import 'local_engine.dart';
import 'local_protocol.dart';
import 'process_transport.dart';

/// Explicit developer configuration only; never derived from model output.
LocalEngine? configuredLocalEngine() {
  if (!Platform.isLinux) return null;
  final env = Platform.environment;
  final runner = env['CORVUS_LOCAL_RUNNER'];
  final model = env['CORVUS_LOCAL_MODEL'];
  final library = env['CORVUS_LLAMA_LIB_DIR'];
  if (runner == null || model == null || library == null) return null;
  if (![runner, model, library].every((path) => path.startsWith('/')) ||
      !model.endsWith('.gguf') ||
      !File(runner).existsSync() ||
      !File(model).existsSync() ||
      !File('$library/libcorvus_llama.so').existsSync()) {
    return null;
  }
  return LocalProcessEngine(runner, model, library);
}

class LocalProcessEngine implements LocalEngine, IdentifiedEngine {
  LocalProcessEngine(this._runner, this._model, this._library);

  final String _runner;
  final String _model;
  final String _library;

  @override
  String get modelId => 'gguf:configured';

  @override
  Stream<EngineEvent> generate(String prompt) {
    final input = utf8.encode(prompt);
    if (input.length > maxPromptBytes || prompt.trim().isEmpty) {
      return Stream.value(const EngineEvent(EngineEventType.error));
    }
    return ProcessRun(
      _runner, [_model], {'LD_LIBRARY_PATH': _library}, input,
    ).events;
  }
}
