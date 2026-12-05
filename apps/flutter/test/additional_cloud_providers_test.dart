// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/chat/local_protocol.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'cloud_consent_test.dart' show RecordingEngine, chooseCloud;

void main() {
  test('OpenRouter accepts only a concrete publisher/model identifier', () {
    bool valid(String model) =>
        validCloudModel(model, provider: CloudProvider.openrouter);
    expect(valid('publisher/model-2.0'), isTrue);
    for (final model in [
      'model',
      'openrouter/auto',
      'publisher/model:online',
      'publisher/model/extra',
      'publisher/model\n',
      'publisher/..',
      '/model',
      'publisher/',
    ]) {
      expect(valid(model), isFalse, reason: model);
    }
    expect(validCloudModel('publisher/model', provider: CloudProvider.xai),
        isFalse);
    expect(validCloudModel('fixture', provider: CloudProvider.deepseek),
        isTrue);
  });
  for (final (provider, label, modelId) in [
    (CloudProvider.deepseek, 'DeepSeek', 'fixture'),
    (CloudProvider.xai, 'xAI', 'fixture'),
    (CloudProvider.openrouter, 'OpenRouter', 'publisher/model'),
  ]) {
    testWidgets('$label is sent only after explicit authorization',
        (tester) async {
      final engine = RecordingEngine();
      var calls = 0;
      await tester.pumpWidget(CorvusApp(cloudFactory: (selected, model, key) {
        expect(selected, provider);
        expect(model, modelId);
        expect(key, 'fixture-key');
        calls++;
        return engine;
      }));
      await tester.pumpAndSettle();
      await chooseCloud(tester);
      await tester.enterText(find.byType(TextField), 'Fixture prompt');
      await tester.pumpAndSettle();
      await tester.tap(find.byTooltip('Send message'));
      await tester.pumpAndSettle();
      final picker = find.byKey(const Key('cloud-provider'));
      await tester.ensureVisible(picker);
      await tester.tap(picker);
      await tester.pumpAndSettle();
      await tester.tap(find.text(label).last);
      await tester.pumpAndSettle();

      final model = find.byKey(const Key('cloud-model'));
      final key = find.byKey(const Key('cloud-key'));
      await tester.ensureVisible(model);
      await tester.enterText(model, modelId);
      await tester.ensureVisible(key);
      await tester.enterText(key, 'fixture-key');
      await tester.pumpAndSettle();
      expect(calls, 0);
      await tester.tap(find.widgetWithText(FilledButton, 'Authorize and send'));
      await tester.pumpAndSettle();
      expect(calls, 1);
      expect(engine.prompts, ['Fixture prompt']);
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump();
    }, timeout: const Timeout(Duration(seconds: 30)));
  }
}
