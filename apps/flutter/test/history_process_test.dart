// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:io';
import 'dart:math';

import 'package:corvus_llm/features/history/history_process.dart';
import 'package:corvus_llm/features/history/history_repository.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('real Rust worker restores a local SQLite archive across processes',
      () async {
    final repository = configuredHistoryRepository();
    if (repository == null) {
      expect(Platform.environment['CORVUS_REQUIRE_HISTORY_TEST'], isNot('1'));
      return;
    }
    final id = 'fixture-${Random.secure().nextInt(1 << 30)}';
    const turn = HistoryTurn(user: 'Bonjour 世界', assistant: 'Partial 🐦',
        model: 'gguf:configured', remote: false, status: 'cancelled');
    await repository.save(id, [turn]);
    final reopened = configuredHistoryRepository()!;
    expect(await reopened.listIds(), contains(id));
    final archive = await reopened.load(id);
    expect(archive.turns.single.toJson(), turn.toJson());
    await expectLater(reopened.save(id, [turn]), throwsFormatException);
    await expectLater(reopened.delete(id, archive.revision + 1),
        throwsFormatException);
    await reopened.delete(id, archive.revision);
    expect(await repository.listIds(), isNot(contains(id)));
    await expectLater(repository.load(id), throwsFormatException);
  }, timeout: const Timeout(Duration(seconds: 120)));
}
