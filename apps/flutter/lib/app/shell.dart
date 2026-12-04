// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../features/chat/chat_page.dart';
import '../features/chat/chat_session.dart';
import '../features/chat/local_engine.dart';
import '../features/chat/model_status_sheet.dart';
import '../features/settings/settings_page.dart';
import '../features/workspaces/workspace_page.dart';
import '../l10n/generated/app_localizations.dart';
import 'destination.dart';
import 'navigation_drawer.dart';

class CorvusShell extends StatefulWidget {
  const CorvusShell({
    super.key,
    required this.engine,
    this.cloudFactory,
    required this.locale,
    required this.themeMode,
    required this.onLocaleChanged,
    required this.onThemeChanged,
  });

  final LocalEngine? engine;
  final CloudEngineFactory? cloudFactory;
  final Locale? locale;
  final ThemeMode themeMode;
  final ValueChanged<Locale?> onLocaleChanged;
  final ValueChanged<ThemeMode> onThemeChanged;

  @override
  State<CorvusShell> createState() => _CorvusShellState();
}

class _CorvusShellState extends State<CorvusShell> {
  Destination _destination = Destination.chat;
  final _draft = TextEditingController();
  late final ChatSession _session = ChatSession(widget.engine, cloudAvailable: widget.cloudFactory != null);

  void _newChat() {
    _session.reset();
    _draft.clear();
  }

  @override
  void dispose() {
    _session.dispose();
    _draft.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    final isChat = _destination == Destination.chat;
    return Scaffold(
      drawer: CorvusNavigationDrawer(
        selected: _destination,
        onSelected: (destination) {
          Navigator.of(context).pop();
          setState(() => _destination = destination);
        },
      ),
      appBar: AppBar(
        title: isChat
            ? TextButton(
                onPressed: () => showModelStatusSheet(
                  context,
                  configured: widget.engine != null,
                  cloudAvailable: _session.cloudAvailable,
                  cloudSelected: _session.cloudSelected,
                  onSelection: _session.busy ? null : _session.selectCloud,
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(strings.appName),
                    const Icon(Icons.expand_more),
                  ],
                ),
              )
            : Text(_destination.label(strings)),
        actions: [
          if (isChat)
            IconButton(
              tooltip: strings.newChat,
              onPressed: _newChat,
              icon: const Icon(Icons.edit_square),
            ),
        ],
      ),
      body: _body(strings),
    );
  }

  Widget _body(AppLocalizations strings) => switch (_destination) {
        Destination.chat => ChatPage(controller: _draft, session: _session, cloudFactory: widget.cloudFactory),
        Destination.companion => WorkspacePage(
            icon: Destination.companion.icon,
            title: strings.companion,
            description: strings.companionStatus,
          ),
        Destination.work => WorkspacePage(
            icon: Destination.work.icon,
            title: strings.work,
            description: strings.workStatus,
          ),
        Destination.settings => SettingsPage(
            locale: widget.locale,
            themeMode: widget.themeMode,
            onLocaleChanged: widget.onLocaleChanged,
            onThemeChanged: widget.onThemeChanged,
          ),
      };
}
