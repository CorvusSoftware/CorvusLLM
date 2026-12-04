// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../features/chat/local_engine.dart';
import '../l10n/generated/app_localizations.dart';
import 'shell.dart';
import 'theme.dart';

class CorvusApp extends StatefulWidget {
  const CorvusApp({super.key, this.engine, this.cloudFactory});

  final LocalEngine? engine;
  final CloudEngineFactory? cloudFactory;

  @override
  State<CorvusApp> createState() => _CorvusAppState();
}

class _CorvusAppState extends State<CorvusApp> {
  Locale? _locale;
  ThemeMode _themeMode = ThemeMode.system;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      onGenerateTitle: (context) => AppLocalizations.of(context)!.appName,
      theme: corvusTheme(Brightness.light),
      darkTheme: corvusTheme(Brightness.dark),
      themeMode: _themeMode,
      locale: _locale,
      supportedLocales: AppLocalizations.supportedLocales,
      localizationsDelegates: AppLocalizations.localizationsDelegates,
      localeResolutionCallback: (locale, supported) {
        for (final candidate in supported) {
          if (candidate.languageCode == locale?.languageCode) {
            return candidate;
          }
        }
        return const Locale('en');
      },
      home: CorvusShell(
        engine: widget.engine,
        cloudFactory: widget.cloudFactory,
        locale: _locale,
        themeMode: _themeMode,
        onLocaleChanged: (locale) => setState(() => _locale = locale),
        onThemeChanged: (mode) => setState(() => _themeMode = mode),
      ),
    );
  }
}
