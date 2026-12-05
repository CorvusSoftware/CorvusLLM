// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/credentials/credential_repository.dart';
import 'package:corvus_llm/features/credentials/credential_settings_page.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

class FixtureEngine implements ChatEngine {
  final prompts = <String>[];

  @override
  Stream<EngineEvent> generate(String prompt) {
    prompts.add(prompt);
    return Stream.fromIterable(const [
      EngineEvent(EngineEventType.delta, 'Saved key response'),
      EngineEvent(EngineEventType.done),
    ]);
  }
}

class FixtureCredentials implements CredentialRepository {
  String? key;
  int authorizations = 0;
  int deletions = 0;
  final engine = FixtureEngine();

  @override
  Future<void> save(CloudProvider provider, String value) async {
    expect(provider, CloudProvider.openai);
    key = value;
  }

  @override
  Future<void> delete(CloudProvider provider) async {
    expect(provider, CloudProvider.openai);
    deletions++;
    key = null;
  }

  @override
  ChatEngine authorize(CloudProvider provider, String model) {
    expect(provider, CloudProvider.openai);
    expect(model, 'fixture-model');
    authorizations++;
    return engine;
  }
}

Future<void> chooseCloud(WidgetTester tester) async {
  await tester.tap(find.text('CorvusLLM'));
  await tester.pumpAndSettle();
  await tester.tap(find.text('Cloud · API'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('settings save a masked key and require confirmed deletion', (tester) async {
    final credentials = FixtureCredentials();
    await tester.pumpWidget(CorvusApp(credentials: credentials));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Open navigation menu'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('API credentials'));
    await tester.tap(find.text('API credentials'));
    await tester.pumpAndSettle();
    expect(find.byType(CredentialSettingsPage), findsOneWidget);
    final field = find.byKey(const Key('vault-openai-key'));
    expect(tester.widget<TextField>(field).obscureText, isTrue);
    await tester.enterText(field, 'fixture-key');
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('Save or replace key'));
    await tester.tap(find.text('Save or replace key'));
    await tester.pumpAndSettle();
    expect(credentials.key, 'fixture-key');
    expect(tester.widget<TextField>(field).controller!.text, isEmpty);
    expect(credentials.authorizations, 0);
    await tester.ensureVisible(find.text('Delete saved key'));
    await tester.tap(find.text('Delete saved key'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    expect(credentials.deletions, 0);
    await tester.tap(find.text('Delete saved key'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Delete saved key'));
    await tester.pumpAndSettle();
    expect(credentials.deletions, 1);
    expect(credentials.key, isNull);
  }, timeout: const Timeout(Duration(seconds: 30)));

  testWidgets('saved credential is optional and still requires per-message consent',
      (tester) async {
    final credentials = FixtureCredentials();
    await tester.pumpWidget(CorvusApp(
      credentials: credentials,
      cloudFactory: (_, __, ___) => throw StateError('Inline path unexpected'),
    ));
    await tester.pumpAndSettle();
    await chooseCloud(tester);
    await tester.enterText(find.byType(TextField), 'Approved text');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    final saved = find.text('Use saved system key');
    await tester.ensureVisible(saved);
    await tester.tap(saved);
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('cloud-key')), findsNothing);
    expect(credentials.authorizations, 0);
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    expect(credentials.authorizations, 0);
    expect(find.text('Approved text'), findsOneWidget);
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('cloud-key')), findsOneWidget);
    final model = find.byKey(const Key('cloud-model'));
    await tester.ensureVisible(model);
    await tester.enterText(model, 'fixture-model');
    await tester.ensureVisible(saved);
    await tester.tap(saved);
    await tester.pumpAndSettle();
    expect(credentials.authorizations, 0);
    await tester.tap(find.text('Authorize and send'));
    await tester.pumpAndSettle();
    expect(credentials.authorizations, 1);
    expect(credentials.engine.prompts, ['Approved text']);
    expect(find.text('Saved key response'), findsOneWidget);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
