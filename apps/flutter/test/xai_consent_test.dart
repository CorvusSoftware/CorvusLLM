// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'cloud_consent_test.dart' show RecordingEngine, chooseCloud;

void main() {
  testWidgets('xAI names the destination before sending',
      (tester) async {
    final engine = RecordingEngine();
    var calls = 0;
    await tester.pumpWidget(CorvusApp(cloudFactory: (provider, model, key) {
      expect(provider, CloudProvider.xai);
      expect(model, 'fixture-model');
      expect(key, 'xai-fixture');
      calls++;
      return engine;
    }));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'xAI fixture text');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    final picker = find.byKey(const Key('cloud-provider'));
    await tester.ensureVisible(picker);
    await tester.tap(picker);
    await tester.pumpAndSettle();
    await tester.tap(find.text('xAI').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('api.x.ai'), findsOneWidget);
    final model = find.byKey(const Key('cloud-model'));
    final key = find.byKey(const Key('cloud-key'));
    await tester.ensureVisible(model);
    await tester.enterText(model, 'fixture-model');
    await tester.ensureVisible(key);
    await tester.enterText(key, 'xai-fixture');
    await tester.pumpAndSettle();
    expect(calls, 0);
    await tester.tap(find.widgetWithText(FilledButton, 'Authorize and send'));
    await tester.pumpAndSettle();
    expect(calls, 1);
    expect(engine.prompts, ['xAI fixture text']);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
