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
  return (provider, model, key) => _CloudProcessEngine(runner, provider, model, key);
}

/// Constructed only after a per-message confirmation. The worker resolves the key.
ChatEngine savedCloudEngine(String runner, CloudProvider provider, String model, String bus) =>
    _CloudProcessEngine(runner, provider, model, null, vaultBus: bus);

class _CloudProcessEngine implements ChatEngine, IdentifiedEngine {
  _CloudProcessEngine(this._runner, this._provider, this._model, this._key, {String? vaultBus})
      : _vaultBus = vaultBus;

  final String _runner;
  final CloudProvider _provider;
  final String _model;
  String? _key;
  final String? _vaultBus;
  bool _used = false;

  @override
  String get modelId => '${_provider.name}:$_model';

  @override
  Stream<EngineEvent> generate(String prompt) {
    if (_used) return Stream.value(const EngineEvent(EngineEventType.error));
    _used = true;
    final key = _key;
    final bus = _vaultBus;
    _key = null;
    if (!validCloudModel(_model, provider: _provider) ||
        (bus == null && (key == null || !validApiKey(key))) ||
        prompt.trim().isEmpty || utf8.encode(prompt).length > maxPromptBytes) {
      return Stream.value(const EngineEvent(EngineEventType.error));
    }
    final input = utf8.encode(jsonEncode({
      'v': 1,
      'mode': 'cloud',
      'provider': _provider.name,
      'consent': true,
      'model': _model,
      if (bus != null) 'credential': 'vault' else 'key': key,
      'prompt': prompt,
    }));
    return ProcessRun(_runner, const [],
        bus == null ? const {} : {'DBUS_SESSION_BUS_ADDRESS': bus}, input).events;
  }
}
