// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'history_repository.dart';

/// Developer configuration only. The worker verifies directory/file privacy.
HistoryRepository? configuredHistoryRepository() {
  if (!Platform.isLinux) return null;
  final runner = Platform.environment['CORVUS_HISTORY_RUNNER'];
  final database = Platform.environment['CORVUS_HISTORY_DB'];
  if (runner == null || database == null ||
      !runner.startsWith('/') || !database.startsWith('/') ||
      !database.endsWith('.sqlite3') || !File(runner).existsSync()) {
    return null;
  }
  return HistoryProcessRepository(runner, database);
}

class HistoryProcessRepository implements HistoryRepository {
  HistoryProcessRepository(this._runner, this._database);

  final String _runner;
  final String _database;

  Future<Map<String, dynamic>> _request(Map<String, Object> fields) async {
    final input = utf8.encode(jsonEncode({'v': 1, ...fields}));
    if (input.length > maxHistoryWireBytes) {
      throw const FormatException('Archive wire limit');
    }
    final process = await Process.start(
      _runner, [_database], runInShell: false, includeParentEnvironment: false,
      environment: const {},
    );
    var timedOut = false;
    final timer = Timer(const Duration(seconds: 15), () {
      timedOut = true;
      process.kill(ProcessSignal.sigkill);
    });
    try {
      final results = await Future.wait<Object?>([
        _writeInput(process, input),
        _readOutput(process),
        process.stderr.drain<void>().then<Object?>((_) => null),
        process.exitCode,
      ]);
      if (timedOut || results[3] != 0) {
        throw const FormatException('Archive worker failure');
      }
      final value = jsonDecode(utf8.decode(results[1]! as List<int>));
      if (value is! Map<String, dynamic> || value['v'] != 1 ||
          value['ok'] != true || value['result'] is! Map<String, dynamic>) {
        throw const FormatException('Archive request failed');
      }
      return value['result'] as Map<String, dynamic>;
    } finally {
      timer.cancel();
    }
  }

  Future<Object?> _writeInput(Process process, List<int> input) async {
    try {
      process.stdin.add(input);
      await process.stdin.flush();
      await process.stdin.close();
    } finally {
      input.fillRange(0, input.length, 0);
    }
    return null;
  }

  Future<List<int>> _readOutput(Process process) async {
    final bytes = <int>[];
    await for (final chunk in process.stdout) {
      if (bytes.length + chunk.length > maxHistoryWireBytes) {
        process.kill(ProcessSignal.sigkill);
        throw const FormatException('Archive wire limit');
      }
      bytes.addAll(chunk);
    }
    return bytes;
  }

  @override
  Future<List<String>> listIds() async {
    final result = await _request({'op': 'list'});
    final ids = result['ids'];
    if (ids is! List || ids.length > 1000 ||
        ids.any((id) => id is! String ||
            !RegExp(r'^[a-zA-Z0-9_-]{1,128}$').hasMatch(id))) {
      throw const FormatException('Invalid archive list');
    }
    return ids.cast<String>();
  }

  @override
  Future<void> save(String id, List<HistoryTurn> turns) async {
    validateHistoryTurns(turns);
    await _request({'op': 'save', 'id': id,
      'turns': turns.map((turn) => turn.toJson()).toList()});
  }

  @override
  Future<HistoryArchive> load(String id) async {
    final result = await _request({'op': 'load', 'id': id});
    final revision = result['revision'];
    final values = result['turns'];
    if (revision is! int || revision <= 0 ||
        values is! List || values.isEmpty || values.length > 128) {
      throw const FormatException('Invalid archive');
    }
    final turns = values.map(HistoryTurn.fromJson).toList();
    validateHistoryTurns(turns);
    return HistoryArchive(id, revision, turns);
  }

  @override
  Future<void> delete(String id, int revision) async {
    await _request({'op': 'delete', 'id': id, 'revision': revision});
  }
}
