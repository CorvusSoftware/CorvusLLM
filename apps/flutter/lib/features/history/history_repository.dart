// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';

const maxArchiveBytes = 1024 * 1024;
const maxHistoryWireBytes = 8 * 1024 * 1024;

class HistoryTurn {
  const HistoryTurn({
    required this.user,
    required this.assistant,
    required this.model,
    required this.remote,
    required this.status,
  });

  final String user;
  final String assistant;
  final String model;
  final bool remote;
  final String status;

  Map<String, Object> toJson() => {
        'user': user,
        'assistant': assistant,
        'model': model,
        'location': remote ? 'remote' : 'device',
        'status': status,
      };

  factory HistoryTurn.fromJson(Object? value) {
    if (value is! Map<String, dynamic> || value.length != 5) {
      throw const FormatException('Invalid archive turn');
    }
    final user = value['user'];
    final assistant = value['assistant'];
    final model = value['model'];
    final location = value['location'];
    final status = value['status'];
    if (user is! String || user.trim().isEmpty ||
        assistant is! String || model is! String || model.trim().isEmpty ||
        (location != 'device' && location != 'remote') ||
        status is! String ||
        !const ['interrupted', 'done', 'cancelled', 'error', 'invalid', 'limit']
            .contains(status)) {
      throw const FormatException('Invalid archive turn');
    }
    final turn = HistoryTurn(user: user, assistant: assistant, model: model,
        remote: location == 'remote', status: status);
    validateHistoryTurns([turn]);
    return turn;
  }
}

void validateHistoryTurns(List<HistoryTurn> turns) {
  if (turns.isEmpty || turns.length > 128) {
    throw const FormatException('Archive turn limit');
  }
  var total = 0;
  for (final turn in turns) {
    final user = utf8.encode(turn.user).length;
    final assistant = utf8.encode(turn.assistant).length;
    final model = utf8.encode(turn.model).length;
    if (user > 64 * 1024 || assistant > 256 * 1024 || model > 256 ||
        turn.user.trim().isEmpty || turn.model.trim().isEmpty) {
      throw const FormatException('Archive turn limit');
    }
    total += user + assistant + model;
    if (total > maxArchiveBytes) {
      throw const FormatException('Archive size limit');
    }
  }
}

class HistoryArchive {
  HistoryArchive(this.id, this.revision, List<HistoryTurn> turns)
      : turns = List.unmodifiable(turns);

  final String id;
  final int revision;
  final List<HistoryTurn> turns;
}

/// Explicit local snapshots; saves always create new copies.
abstract interface class HistoryRepository {
  Future<List<String>> listIds();
  Future<void> save(String id, List<HistoryTurn> turns);
  Future<HistoryArchive> load(String id);
  Future<void> delete(String id, int revision);
}
