// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';

import '../history/history_repository.dart';
import 'local_engine.dart';
import 'local_protocol.dart';

enum ChatStatus { streaming, done, limit, error, cancelled, interrupted, invalid }

class ChatTurn {
  ChatTurn(this.user, {required this.modelId, required this.remote});

  factory ChatTurn.fromArchive(HistoryTurn record) {
    return ChatTurn(record.user, modelId: record.model, remote: record.remote)
      .._assistant = record.assistant
      .._status = ChatStatus.values.byName(record.status);
  }

  HistoryTurn toArchive() => HistoryTurn(
    user: user, assistant: assistant, model: modelId, remote: remote,
    status: status == ChatStatus.streaming ? 'interrupted' : status.name,
  );

  final String user;
  final String modelId;
  final bool remote;
  String _assistant = '';
  ChatStatus _status = ChatStatus.streaming;

  String get assistant => _assistant;
  ChatStatus get status => _status;
}

/// Presentation state only; Rust owns routing and generation.
class ChatSession extends ChangeNotifier {
  ChatSession(LocalEngine? engine, {this.cloudAvailable = false}) : _engine = engine;

  LocalEngine? _engine;
  LocalEngine? get engine => _engine;

  void selectLocalEngine(LocalEngine engine) {
    if (busy) return;
    _engine = engine;
    _cloudSelected = false;
    notifyListeners();
  }
  final bool cloudAvailable;
  bool _cloudSelected = false;

  bool get cloudSelected => _cloudSelected;

  void selectCloud(bool selected) {
    if (busy || (selected && !cloudAvailable)) return;
    _cloudSelected = selected;
    notifyListeners();
  }
  final List<ChatTurn> _turns = [];
  StreamSubscription<EngineEvent>? _subscription;
  int _revision = 0;

  List<ChatTurn> get turns => List.unmodifiable(_turns);
  bool get busy => _turns.isNotEmpty &&
      _turns.last.status == ChatStatus.streaming;
  bool get canSend => (_cloudSelected ? cloudAvailable : engine != null) &&
      !busy && _turns.length < 128;

  bool send(String text, {ChatEngine? authorizedCloud}) {
    if (_cloudSelected != (authorizedCloud != null)) return false;
    final selectedEngine = _cloudSelected ? authorizedCloud : engine;
    if (!canSend || text.trim().isEmpty ||
        utf8.encode(text).length > maxPromptBytes) {
      return false;
    }
    final Object? identity = selectedEngine;
    final modelId = identity is IdentifiedEngine
        ? identity.modelId
        : (_cloudSelected ? 'unknown:remote' : 'unknown:local');
    final turn = ChatTurn(text, modelId: modelId, remote: _cloudSelected);
    _turns.add(turn);
    final revision = ++_revision;
    notifyListeners();
    try {
      _subscription = selectedEngine!.generate(text).listen(
        (event) => _apply(revision, turn, event),
        onError: (Object _) => _finish(revision, turn, ChatStatus.error),
        onDone: () => _finish(revision, turn, ChatStatus.error),
      );
    } catch (_) {
      _finish(revision, turn, ChatStatus.error);
    }
    return true;
  }

  void _apply(int revision, ChatTurn turn, EngineEvent event) {
    if (revision != _revision || turn.status != ChatStatus.streaming) return;
    if (event.type == EngineEventType.delta) {
      turn._assistant += event.text;
      notifyListeners();
      return;
    }
    final status = switch (event.type) {
      EngineEventType.done => ChatStatus.done,
      EngineEventType.limit => ChatStatus.limit,
      _ => ChatStatus.error,
    };
    _finish(revision, turn, status);
  }

  void _finish(int revision, ChatTurn turn, ChatStatus status) {
    if (revision != _revision || turn.status != ChatStatus.streaming) return;
    turn._status = status;
    notifyListeners();
  }

  void cancel() {
    if (!busy) return;
    _revision++;
    _turns.last._status = ChatStatus.cancelled;
    _detach();
    notifyListeners();
  }

  void restore(HistoryArchive archive) {
    if (busy) return;
    validateHistoryTurns(archive.turns);
    final restored = archive.turns.map(ChatTurn.fromArchive).toList();
    if (restored.any((turn) => turn.status == ChatStatus.streaming)) {
      throw const FormatException('Active archive turn');
    }
    _revision++;
    _detach();
    _turns
      ..clear()
      ..addAll(restored);
    _cloudSelected = false;
    notifyListeners();
  }

  void reset() {
    _revision++;
    _detach();
    _turns.clear();
    _cloudSelected = false;
    notifyListeners();
  }

  void _detach() {
    final subscription = _subscription;
    _subscription = null;
    if (subscription != null) unawaited(subscription.cancel());
  }

  @override
  void dispose() {
    _revision++;
    _detach();
    super.dispose();
  }
}
