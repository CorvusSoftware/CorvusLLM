// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:io';

import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/models/model_process.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('real GGUF import, reopen, verify, generate, and refuse missing weights',
      () async {
    final repository = configuredModelRepository();
    if (repository == null) {
      expect(Platform.environment['CORVUS_REQUIRE_MODEL_TEST'], isNot('1'));
      return;
    }
    const checksum = '047bf46455a544931cff6fef14d7910154c56afbc23ab1c5e56a72e69912c04b';
    const id = 'gguf:$checksum';
    final source = Platform.environment['CORVUS_LOCAL_MODEL']!;
    final directory = Platform.environment['CORVUS_MANAGED_MODELS']!;
    final weights = File('$directory/$checksum.gguf');
    expect((await repository.list()).models, isEmpty);
    await expectLater(repository.importGguf(source, '0' * 64, 'fixture'),
        throwsFormatException);
    expect((await repository.list()).models, isEmpty);
    await repository.importGguf(source, checksum, 'fixture');
    final reopened = configuredModelRepository()!;
    final registry = await reopened.list();
    expect(registry.models.single.id, id);
    expect(registry.preferred, isNull);
    final engine = await reopened.select(id);
    expect((engine as IdentifiedEngine).modelId, id);
    expect((await repository.list()).preferred, id);
    final events = await engine.generate('Once upon a time').toList();
    expect(events.length, greaterThan(1));
    expect(events.last.type, anyOf(EngineEventType.done, EngineEventType.limit));
    expect(events.take(events.length - 1).every((e) => e.type == EngineEventType.delta), isTrue);
    await weights.delete();
    final refused = await engine.generate('private fixture').toList();
    expect(refused.map((e) => e.type).toList(), [EngineEventType.error]);
    await expectLater(reopened.select(id), throwsFormatException);
  }, timeout: const Timeout(Duration(seconds: 150)));
}
