// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/chat_session.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'cloud_consent_test.dart' show RecordingEngine, chooseCloud;

void main() {
  testWidgets('Gemini validates bare model ID before confirming', (tester) async {
    final engine = RecordingEngine();
    var calls = 0;
    await tester.pumpWidget(CorvusApp(cloudFactory: (provider, model, key) {
      expect(provider, CloudProvider.gemini);
      expect(model, 'fixture-2.5');
      expect(key, 'gemini-key');
      calls++;
      return engine;
    }));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'Gemini fixture text');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    final picker = find.byKey(const Key('cloud-provider'));
    await tester.ensureVisible(picker);
    await tester.tap(picker);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Google Gemini').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('generativelanguage.googleapis.com'), findsOneWidget);
    final model = find.byKey(const Key('cloud-model'));
    final key = find.byKey(const Key('cloud-key'));
    await tester.ensureVisible(model);
    await tester.enterText(model, 'fixture:generateContent');
    await tester.ensureVisible(key);
    await tester.enterText(key, 'gemini-key');
    await tester.pumpAndSettle();
    final confirm = find.widgetWithText(FilledButton, 'Authorize and send');
    expect(tester.widget<FilledButton>(confirm).onPressed, isNull);
    expect(calls, 0);
    await tester.ensureVisible(model);
    await tester.enterText(model, 'fixture-2.5');
    await tester.pumpAndSettle();
    await tester.tap(confirm);
    await tester.pumpAndSettle();
    expect(calls, 1);
    expect(engine.prompts, ['Gemini fixture text']);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
