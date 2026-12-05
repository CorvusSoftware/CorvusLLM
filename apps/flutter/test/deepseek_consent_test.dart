// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'cloud_consent_test.dart' show RecordingEngine, chooseCloud;

void main() {
  testWidgets('DeepSeek names the destination before sending',
      (tester) async {
    final engine = RecordingEngine();
    var calls = 0;
    await tester.pumpWidget(CorvusApp(cloudFactory: (provider, model, key) {
      expect(provider, CloudProvider.deepseek);
      expect(model, 'fixture-model');
      expect(key, 'deepseek-fixture');
      calls++;
      return engine;
    }));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'DeepSeek fixture text');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    final picker = find.byKey(const Key('cloud-provider'));
    await tester.ensureVisible(picker);
    await tester.tap(picker);
    await tester.pumpAndSettle();
    await tester.tap(find.text('DeepSeek').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('api.deepseek.com'), findsOneWidget);
    final model = find.byKey(const Key('cloud-model'));
    final key = find.byKey(const Key('cloud-key'));
    await tester.ensureVisible(model);
    await tester.enterText(model, 'fixture-model');
    await tester.ensureVisible(key);
    await tester.enterText(key, 'deepseek-fixture');
    await tester.pumpAndSettle();
    expect(calls, 0);
    await tester.tap(find.widgetWithText(FilledButton, 'Authorize and send'));
    await tester.pumpAndSettle();
    expect(calls, 1);
    expect(engine.prompts, ['DeepSeek fixture text']);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
