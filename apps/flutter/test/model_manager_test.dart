// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:corvus_llm/features/chat/local_engine.dart';
import 'package:corvus_llm/features/models/model_repository.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

final modelId = 'gguf:${'a' * 64}';

class FixtureEngine implements LocalEngine, IdentifiedEngine {
  final prompts = <String>[];
  @override
  String get modelId => 'gguf:${'a' * 64}';

  @override
  Stream<EngineEvent> generate(String prompt) {
    prompts.add(prompt);
    return Stream.fromIterable(const [
      EngineEvent(EngineEventType.delta, 'Managed answer'),
      EngineEvent(EngineEventType.done),
    ]);
  }
}

class FixtureRepository implements ModelRepository {
  final engine = FixtureEngine();
  bool fail = true;
  int selections = 0;

  @override
  Future<ModelRegistry> list() async =>
      ModelRegistry([RegisteredModel(modelId, 1024, 'fixture')], modelId);

  @override
  Future<void> importGguf(String path, String checksum, String license) async {}

  @override
  Future<LocalEngine> select(String id) async {
    selections++;
    expect(id, modelId);
    if (fail) throw const FormatException('Probe failed');
    return engine;
  }
}

void main() {
  testWidgets('registered preference does not activate a model until verification',
      (tester) async {
    final repository = FixtureRepository();
    await tester.pumpWidget(CorvusApp(modelRepository: repository));
    await tester.pumpAndSettle();
    await tester.tap(find.text('CorvusLLM'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Manage models'));
    await tester.pumpAndSettle();
    expect(repository.selections, 0);
    expect(find.text(modelId), findsOneWidget);
    await tester.tap(find.byTooltip('Verify and select'));
    await tester.pumpAndSettle();
    expect(find.text('Model operation failed. Refresh to check the registry.'), findsOneWidget);
    expect(repository.engine.prompts, isEmpty);
    repository.fail = false;
    await tester.tap(find.byTooltip('Verify and select'));
    await tester.pumpAndSettle();
    expect(find.byType(TextField), findsOneWidget);
    await tester.enterText(find.byType(TextField), 'Managed prompt');
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Send message'));
    await tester.pumpAndSettle();
    expect(repository.selections, 2);
    expect(repository.engine.prompts, ['Managed prompt']);
    expect(find.text('Managed answer'), findsOneWidget);
  }, timeout: const Timeout(Duration(seconds: 30)));
}
