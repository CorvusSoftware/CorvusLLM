// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/chat/local_protocol.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'cloud_consent_test.dart' show RecordingEngine, chooseCloud;

void main() {
  test('OpenRouter accepts only a publisher/model identifier', () {
    bool valid(String model) =>
        validCloudModel(model, provider: CloudProvider.openrouter);
    expect(valid('publisher/model-2.0'), isTrue);
    for (final model in [
      'model',
      'OpenRouter/auto',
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
  });

  testWidgets('OpenRouter discloses upstream routing before sending',
      (tester) async {
    final engine = RecordingEngine();
    var calls = 0;
    await tester.pumpWidget(CorvusApp(cloudFactory: (provider, model, key) {
      expect(provider, CloudProvider.openrouter);
      expect(model, 'publisher/model');
      expect(key, 'openrouter-fixture');
      calls++;
      return engine;
    }));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'OpenRouter fixture text');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    final picker = find.byKey(const Key('cloud-provider'));
    await tester.ensureVisible(picker);
    await tester.tap(picker);
    await tester.pumpAndSettle();
    await tester.tap(find.text('OpenRouter').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('openrouter.ai and the upstream provider'), findsOneWidget);
    final model = find.byKey(const Key('cloud-model'));
    final key = find.byKey(const Key('cloud-key'));
    await tester.ensureVisible(model);
    await tester.enterText(model, 'openrouter/auto');
    await tester.ensureVisible(key);
    await tester.enterText(key, 'openrouter-fixture');
    await tester.pumpAndSettle();
    final authorize = find.widgetWithText(FilledButton, 'Authorize and send');
    expect(tester.widget<FilledButton>(authorize).onPressed, isNull);
    await tester.ensureVisible(model);
    await tester.enterText(model, 'publisher/model');
    await tester.pumpAndSettle();
    expect(calls, 0);
    await tester.tap(authorize);
    await tester.pumpAndSettle();
    expect(calls, 1);
    expect(engine.prompts, ['OpenRouter fixture text']);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
