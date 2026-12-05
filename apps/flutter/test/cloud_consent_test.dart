// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/chat_session.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

class RecordingEngine implements ChatEngine {
  final prompts = <String>[];

  @override
  Stream<EngineEvent> generate(String prompt) {
    prompts.add(prompt);
    return Stream.fromIterable(const [
      EngineEvent(EngineEventType.delta, 'Fixture response'),
      EngineEvent(EngineEventType.done),
    ]);
  }
}

Future<void> chooseCloud(WidgetTester tester) async {
  await tester.tap(find.text('CorvusLLM'));
  await tester.pumpAndSettle();
  await tester.tap(find.text('Cloud · API'));
  await tester.pumpAndSettle();
}

void main() {
  test('session rejects cloud engine without selected mode or authorization', () {
    final engine = RecordingEngine();
    final session = ChatSession(null, cloudAvailable: true);
    expect(session.send('private', authorizedCloud: engine), isFalse);
    session.selectCloud(true);
    expect(session.send('private'), isFalse);
    session.reset();
    expect(session.cloudSelected, isFalse);
    expect(engine.prompts, isEmpty);
    session.dispose();
  });

  testWidgets('cloud dismissal preserves the draft and never starts a worker',
      (tester) async {
    var calls = 0;
    await tester.pumpWidget(CorvusApp(cloudFactory: (_, __, ___) {
      calls++;
      return RecordingEngine();
    }));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'Private draft');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    expect(find.text('Authorize this cloud message'), findsOneWidget);
    expect(calls, 0);
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    expect(calls, 0);
    expect(find.text('Private draft'), findsOneWidget);
  }, timeout: const Timeout(Duration(seconds: 30)));

  testWidgets('explicit authorization sends only the confirmed prompt',
      (tester) async {
    final engine = RecordingEngine();
    var calls = 0;
    await tester.pumpWidget(CorvusApp(cloudFactory: (provider, model, key) {
      expect(provider, CloudProvider.openai);
      expect(model, 'fixture-model');
      expect(key, 'fixture-key');
      calls++;
      return engine;
    }));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'Approved text');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    final model = find.byKey(const Key('cloud-model'));
    final key = find.byKey(const Key('cloud-key'));
    await tester.ensureVisible(model);
    await tester.enterText(model, 'fixture-model');
    await tester.ensureVisible(key);
    await tester.enterText(key, 'fixture-key');
    await tester.pumpAndSettle();
    expect(calls, 0);
    await tester.tap(find.text('Authorize and send'));
    await tester.pumpAndSettle();
    expect(calls, 1);
    expect(engine.prompts, ['Approved text']);
    expect(find.text('Fixture response'), findsOneWidget);
    expect(find.text('fixture-key'), findsNothing);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
