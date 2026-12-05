// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';
import 'dart:io';

import '../chat/local_engine.dart';
import '../chat/local_protocol.dart';
import '../chat/process_transport.dart';
import 'model_repository.dart';
import '../process/json_worker.dart';

/// Explicit Linux developer configuration, never supplied by model output.
ModelRepository? configuredModelRepository() {
  if (!Platform.isLinux) return null;
  final env = Platform.environment;
  final catalog = env['CORVUS_CATALOG_RUNNER'];
  final probe = env['CORVUS_PROBE_RUNNER'];
  final runner = env['CORVUS_LOCAL_RUNNER'];
  final database = env['CORVUS_CATALOG_DB'];
  final directory = env['CORVUS_MANAGED_MODELS'];
  final library = env['CORVUS_LLAMA_LIB_DIR'];
  if (catalog == null || probe == null || runner == null ||
      database == null || directory == null || library == null) return null;
  if (![catalog, probe, runner, database, directory, library]
          .every((path) => path.startsWith('/')) ||
      !database.endsWith('.sqlite3') ||
      ![catalog, probe, runner, '$library/libcorvus_llama.so']
          .every((path) => File(path).existsSync()) ||
      !Directory(directory).existsSync()) return null;
  return ModelProcessRepository(catalog, probe, runner, database, directory, library);
}

class ModelProcessRepository implements ModelRepository {
  ModelProcessRepository(this._catalog, this._probe, this._runner,
      this._database, this._directory, this._library);

  final String _catalog;
  final String _probe;
  final String _runner;
  final String _database;
  final String _directory;
  final String _library;

  Future<Map<String, dynamic>> _request(Map<String, Object> fields) async {
    final value = await runJsonWorker(_catalog, [_database, _directory],
        utf8.encode(jsonEncode({'v': 1, ...fields})), const {});
    final result = value['result'];
    if (result is! Map<String, dynamic>) {
      throw const FormatException('Invalid catalog result');
    }
    return result;
  }

  @override
  Future<ModelRegistry> list() async {
    final result = await _request({'op': 'list'});
    final entries = result['entries'];
    final preferred = result['preferred'];
    if (entries is! List || entries.length > 256 ||
        (preferred != null && preferred is! String)) {
      throw const FormatException('Invalid catalog');
    }
    final models = <RegisteredModel>[];
    for (final entry in entries) {
      if (entry is! Map<String, dynamic>) {
        throw const FormatException('Invalid catalog entry');
      }
      if (entry['kind'] == 'openai') continue;
      final id = entry['id'];
      final bytes = entry['bytes'];
      final license = entry['license'];
      if (entry['kind'] != 'gguf' || id is! String || !validGgufId(id) ||
          bytes is! int || bytes < 24 || bytes > 8 * 1024 * 1024 * 1024 ||
          license is! String || utf8.encode(license).length > 512 ||
          license.trim().isEmpty || models.any((model) => model.id == id)) {
        throw const FormatException('Invalid catalog entry');
      }
      models.add(RegisteredModel(id, bytes, license));
    }
    return ModelRegistry(models, preferred as String?);
  }

  @override
  Future<void> importGguf(String path, String checksum, String license) async {
    await _request({'op': 'import', 'path': path, 'checksum': checksum,
      'license': license});
  }

  @override
  Future<LocalEngine> select(String id) async {
    if (!validGgufId(id)) throw const FormatException('Invalid model');
    final result = await runJsonWorker(_probe, [_database, _directory, id],
        const [], {'LD_LIBRARY_PATH': _library});
    if (result['model'] != id || result['context_tokens'] != 512 ||
        result['capability'] != 'text' || result['location'] != 'device') {
      throw const FormatException('Invalid verification');
    }
    await _request({'op': 'prefer', 'id': id});
    return _RegisteredEngine(_runner, _database, _directory, _library, id);
  }
}

class _RegisteredEngine implements LocalEngine, IdentifiedEngine {
  _RegisteredEngine(this._runner, this._database, this._directory,
      this._library, this.modelId);

  final String _runner;
  final String _database;
  final String _directory;
  final String _library;
  @override
  final String modelId;

  @override
  Stream<EngineEvent> generate(String prompt) {
    final input = utf8.encode(prompt);
    if (input.length > maxPromptBytes || prompt.trim().isEmpty) {
      return Stream.value(const EngineEvent(EngineEventType.error));
    }
    return ProcessRun(_runner, ['--registered', _database, _directory, modelId],
        {'LD_LIBRARY_PATH': _library}, input).events;
  }
}
