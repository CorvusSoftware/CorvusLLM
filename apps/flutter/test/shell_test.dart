// SPDX-License-Identifier: AGPL-3.0-only

import 'package:corvus_llm/app/corvus_app.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

Future<void> openDestination(WidgetTester tester, String label) async {
  await tester.tap(find.byTooltip('Open navigation menu'));
  await tester.pumpAndSettle();
  await tester.tap(find.text(label));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('chat is minimal and cannot send without a model', (tester) async {
    await tester.pumpWidget(const CorvusApp());
    await tester.pumpAndSettle();

    expect(find.text('How can I help you?'), findsOneWidget);
    expect(find.text('No model connected'), findsOneWidget);
    expect(find.byType(BottomNavigationBar), findsNothing);
    final sendFinder = find.byWidgetPredicate(
      (widget) => widget is IconButton && widget.tooltip == 'Send message',
    );
    expect(sendFinder, findsOneWidget);
    final send = tester.widget<IconButton>(sendFinder);
    expect(send.onPressed, isNull);

    await tester.enterText(find.byType(TextField), 'Draft');
    await tester.tap(find.byTooltip('New chat'));
    await tester.pumpAndSettle();
    expect(tester.widget<TextField>(find.byType(TextField)).controller!.text,
        isEmpty);
  });

  testWidgets('model sheet states the missing connection', (tester) async {
    await tester.pumpWidget(const CorvusApp());
    await tester.pumpAndSettle();
    await tester.tap(find.text('CorvusLLM'));
    await tester.pumpAndSettle();
    expect(find.text('Model status'), findsOneWidget);
    expect(find.text('No model connected'), findsWidgets);
    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();
    expect(find.text('Model status'), findsNothing);
  });

  testWidgets('drawer opens Companion and Work without fake activity',
      (tester) async {
    await tester.pumpWidget(const CorvusApp());
    await tester.pumpAndSettle();
    await openDestination(tester, 'Companion');
    expect(find.text('Persistent assistance is not connected yet.'),
        findsOneWidget);
    await openDestination(tester, 'Work');
    expect(find.text('Task execution is not connected yet.'), findsOneWidget);
  });

  testWidgets('settings change theme and locale', (tester) async {
    await tester.pumpWidget(const CorvusApp());
    await tester.pumpAndSettle();
    await openDestination(tester, 'Settings');

    await tester.tap(find.byType(DropdownButton<ThemeMode>));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Dark').last);
    await tester.pumpAndSettle();
    expect(
      Theme.of(tester.element(find.text('Appearance'))).brightness,
      Brightness.dark,
    );

    await tester.tap(find.byType(DropdownButton<String>));
    await tester.pumpAndSettle();
    await tester.tap(find.text('French').last);
    await tester.pumpAndSettle();
    expect(find.text('Paramètres'), findsOneWidget);
    expect(find.text('Langue'), findsOneWidget);
  });

  testWidgets('French device locale loads French strings', (tester) async {
    tester.binding.platformDispatcher.localesTestValue = const [Locale('fr')];
    addTearDown(tester.binding.platformDispatcher.clearLocalesTestValue);
    await tester.pumpWidget(const CorvusApp());
    await tester.pumpAndSettle();
    expect(find.text('Comment puis-je vous aider ?'), findsOneWidget);
  });
}
