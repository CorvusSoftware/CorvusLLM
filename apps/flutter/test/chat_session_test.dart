// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

class ControlledEngine implements LocalEngine {
  late StreamController<EngineEvent> controller;
  bool cancelled = false;

  @override
  Stream<EngineEvent> generate(String prompt) {
    controller = StreamController<EngineEvent>(
      onCancel: () {
        cancelled = true;
      },
    );
    return controller.stream;
  }
}

void main() {
  testWidgets('local chat displays streamed text and stops generation',
      (tester) async {
    final engine = ControlledEngine();
    await tester.pumpWidget(CorvusApp(engine: engine));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Bonjour');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    expect(find.text('Bonjour'), findsOneWidget);
    engine.controller.add(const EngineEvent(EngineEventType.delta, 'Salut'));
    await tester.pumpAndSettle();
    expect(find.text('Salut'), findsOneWidget);
    await tester.tap(find.byTooltip('Stop generation'));
    await tester.pumpAndSettle();
    expect(engine.cancelled, isTrue);
    expect(find.text('Generation stopped'), findsOneWidget);
    expect(find.text('Salut'), findsOneWidget);
    // Widget tests run in FakeAsync. Pump the close microtasks instead of
    // awaiting the controller's done future while the fake clock is idle.
    unawaited(engine.controller.close());
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));

  testWidgets('new chat clears history and cancels active generation',
      (tester) async {
    final engine = ControlledEngine();
    await tester.pumpWidget(CorvusApp(engine: engine));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'First');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('New chat'));
    await tester.pumpAndSettle();
    expect(engine.cancelled, isTrue);
    expect(find.text('First'), findsNothing);
    expect(find.text('How can I help you?'), findsOneWidget);
    // Widget tests run in FakeAsync. Pump the close microtasks instead of
    // awaiting the controller's done future while the fake clock is idle.
    unawaited(engine.controller.close());
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
