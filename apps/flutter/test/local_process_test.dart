// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:io';

import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/chat/local_process.dart';
import 'package:corvus_llm/features/chat/local_protocol.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('protocol handles Unicode and rejects unsupported records', () {
    final event = parseLocalEvent('{"v":1,"type":"delta","text":"世界"}');
    expect(event.text, '世界');
    expect(() => parseLocalEvent('{"v":2,"type":"done"}'), throwsFormatException);
    expect(() => parseLocalEvent('{"v":1,"type":"delta"}'), throwsFormatException);
  });

  test('actual Rust process generates local GGUF text', () async {
    final engine = configuredLocalEngine();
    if (engine == null) {
      expect(Platform.environment['CORVUS_REQUIRE_LOCAL_TEST'], isNot('1'));
      return;
    }
    final events = await engine.generate('Once upon a time').toList();
    expect(events.length, greaterThan(1));
    expect(events.take(events.length - 1).every(
        (event) => event.type == EngineEventType.delta), isTrue);
    expect(events.last.type, anyOf(EngineEventType.done, EngineEventType.limit));
    expect(events.where((event) => event.type == EngineEventType.delta)
        .map((event) => event.text).join(), isNotEmpty);
  }, timeout: const Timeout(Duration(seconds: 150)));

  test('actual worker can be cancelled after its first delta', () async {
    final engine = configuredLocalEngine();
    if (engine == null) {
      expect(Platform.environment['CORVUS_REQUIRE_LOCAL_TEST'], isNot('1'));
      return;
    }
    final first = await engine.generate('Once upon a time').first;
    expect(first.type, EngineEventType.delta);
    // Stream.first waits for subscription cancellation. A subsequent worker
    // must still be able to run after the previous process has been reaped.
    final events = await engine.generate('Once upon a time').toList();
    expect(events.last.type, anyOf(EngineEventType.done, EngineEventType.limit));
  }, timeout: const Timeout(Duration(seconds: 150)));
}
