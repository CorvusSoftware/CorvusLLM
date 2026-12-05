// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';

import 'local_engine.dart';

const maxPromptBytes = 64 * 1024;
const maxOutputBytes = 256 * 1024;
const maxWireBytes = 2 * 1024 * 1024;

EngineEvent parseLocalEvent(String line) {
  final value = jsonDecode(line);
  if (value is! Map<String, dynamic> || value['v'] != 1) {
    throw const FormatException('Unsupported protocol');
  }
  switch (value['type']) {
    case 'delta':
      final text = value['text'];
      if (text is! String || text.isEmpty) {
        throw const FormatException('Invalid delta');
      }
      return EngineEvent(EngineEventType.delta, text);
    case 'done':
      return const EngineEvent(EngineEventType.done);
    case 'limit':
      return const EngineEvent(EngineEventType.limit);
    case 'error':
      return const EngineEvent(EngineEventType.error);
    default:
      throw const FormatException('Invalid event');
  }
}

/// Bound input before UTF-8 decoding or line buffering.
Stream<List<int>> boundWire(Stream<List<int>> source) async* {
  var bytes = 0;
  await for (final chunk in source) {
    bytes += chunk.length;
    if (bytes > maxWireBytes) {
      throw const FormatException('Wire limit');
    }
    yield chunk;
  }
}

bool validCloudModel(String model, {CloudProvider? provider}) {
  if (provider == CloudProvider.gemini) {
    return RegExp(r'^[a-zA-Z0-9][a-zA-Z0-9._-]{0,127}
  return model.isNotEmpty &&
      model.length <= 128 &&
      model.codeUnits.every((unit) =>
          (unit >= 48 && unit <= 57) ||
          (unit >= 65 && unit <= 90) ||
          (unit >= 97 && unit <= 122) ||
          const [45, 46, 58, 95].contains(unit));
}

bool validApiKey(String key) => key.isNotEmpty &&
      key.length <= 4096 &&
      key.codeUnits.every((unit) => unit >= 33 && unit <= 126);

bool validCloudInput(String model, String key) =>
    validCloudModel(model) && validApiKey(key);
).hasMatch(model);
  }
  return model.isNotEmpty &&
      model.length <= 128 &&
      model.codeUnits.every((unit) =>
          (unit >= 48 && unit <= 57) ||
          (unit >= 65 && unit <= 90) ||
          (unit >= 97 && unit <= 122) ||
          const [45, 46, 58, 95].contains(unit));
}

bool validApiKey(String key) => key.isNotEmpty &&
      key.length <= 4096 &&
      key.codeUnits.every((unit) => unit >= 33 && unit <= 126);

bool validCloudInput(String model, String key) =>
    validCloudModel(model) && validApiKey(key);
