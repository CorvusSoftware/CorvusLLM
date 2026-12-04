// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/chat_session.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/history/history_repository.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

const fixture = HistoryTurn(user: 'Saved question', assistant: 'Saved answer',
    model: 'openai:fixture', remote: true, status: 'interrupted');

class FixtureRepository implements HistoryRepository {
  final archives = <String, HistoryArchive>{};
  var revision = 0;

  @override
  Future<List<String>> listIds() async => archives.keys.toList();

  @override
  Future<void> save(String id, List<HistoryTurn> turns) async {
    archives[id] = HistoryArchive(id, ++revision, turns);
  }

  @override
  Future<HistoryArchive> load(String id) async => archives[id]!;

  @override
  Future<void> delete(String id, int expected) async {
    if (archives[id]?.revision != expected) {
      throw const FormatException('Conflict');
    }
    archives.remove(id);
  }
}

class FixtureEngine implements LocalEngine, IdentifiedEngine {
  int calls = 0;

  @override
  String get modelId => 'gguf:fixture';

  @override
  Stream<EngineEvent> generate(String prompt) {
    calls++;
    return Stream.fromIterable(const [
      EngineEvent(EngineEventType.delta, 'Fixture answer'),
      EngineEvent(EngineEventType.done),
    ]);
  }
}

Future<void> openHistory(WidgetTester tester) async {
  await tester.tap(find.byTooltip('Open navigation menu'));
  await tester.pumpAndSettle();
  await tester.tap(find.text('Conversation history'));
  await tester.pumpAndSettle();
}

void main() {
  test('restoring an archive resets cloud mode without starting a generation', () {
    final engine = FixtureEngine();
    final session = ChatSession(engine, cloudAvailable: true);
    session.selectCloud(true);
    session.restore(HistoryArchive('saved', 1, [fixture]));
    expect(session.cloudSelected, isFalse);
    expect(session.busy, isFalse);
    expect(session.turns.single.toArchive().toJson(), fixture.toJson());
    expect(engine.calls, 0);
    session.dispose();
  });

  testWidgets('saving is explicit and a saved copy can be reopened', (tester) async {
    final repository = FixtureRepository();
    final engine = FixtureEngine();
    await tester.pumpWidget(CorvusApp(engine: engine, historyRepository: repository));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Fixture question');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    expect(repository.archives, isEmpty);
    FocusManager.instance.primaryFocus?.unfocus();
    await tester.pumpAndSettle();
    await openHistory(tester);
    await tester.tap(find.text('Save current conversation'));
    await tester.pumpAndSettle();
    expect(repository.archives.length, 1);
    expect(repository.archives.values.single.turns.single.model, 'gguf:fixture');
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('New chat'));
    await tester.pumpAndSettle();
    expect(find.text('Fixture question'), findsNothing);
    await openHistory(tester);
    await tester.tap(find.byKey(ValueKey(repository.archives.keys.single)));
    await tester.pumpAndSettle();
    expect(find.byType(LinearProgressIndicator), findsNothing);
    expect(find.text('Open conversation'), findsWidgets);
    await tester.tap(find.widgetWithText(FilledButton, 'Open conversation'));
    await tester.pumpAndSettle();
    expect(find.text('Fixture question'), findsOneWidget);
    expect(find.text('Fixture answer'), findsOneWidget);
    expect(engine.calls, 1);
  }, timeout: const Timeout(Duration(seconds: 30)));

  testWidgets('archive deletion requires confirmation', (tester) async {
    final repository = FixtureRepository();
    await repository.save('saved', [fixture]);
    await tester.pumpWidget(CorvusApp(historyRepository: repository));
    await tester.pumpAndSettle();
    await openHistory(tester);
    await tester.tap(find.byTooltip('Delete saved copy'));
    await tester.pumpAndSettle();
    expect(find.byType(LinearProgressIndicator), findsNothing);
    await tester.tap(find.text('Close').last);
    await tester.pumpAndSettle();
    expect(repository.archives, contains('saved'));
    await tester.tap(find.byTooltip('Delete saved copy'));
    await tester.pumpAndSettle();
    expect(find.byType(LinearProgressIndicator), findsNothing);
    await tester.tap(find.widgetWithText(FilledButton, 'Delete saved copy'));
    await tester.pumpAndSettle();
    expect(repository.archives, isEmpty);
    expect(find.text('No saved conversations'), findsOneWidget);
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
  }, timeout: const Timeout(Duration(seconds: 30)));
}
