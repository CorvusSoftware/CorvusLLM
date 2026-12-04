// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'chat_session.dart';

class ChatHistory extends StatelessWidget {
  const ChatHistory({super.key, required this.turns});

  final List<ChatTurn> turns;

  @override
  Widget build(BuildContext context) {
    return ListView.builder(
      reverse: true,
      padding: const EdgeInsets.all(16),
      itemCount: turns.length,
      itemBuilder: (context, index) =>
          _TurnView(turn: turns[turns.length - index - 1]),
    );
  }
}

class _TurnView extends StatelessWidget {
  const _TurnView({required this.turn});

  final ChatTurn turn;

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    final theme = Theme.of(context);
    final status = switch (turn.status) {
      ChatStatus.streaming => strings.generating,
      ChatStatus.limit => strings.outputLimit,
      ChatStatus.error || ChatStatus.invalid => strings.generationError,
      ChatStatus.interrupted => strings.historyInterrupted,
      ChatStatus.cancelled => strings.cancelled,
      ChatStatus.done => null,
    };
    return Padding(
      padding: const EdgeInsets.only(bottom: 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Align(
            alignment: AlignmentDirectional.centerEnd,
            child: Container(
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: theme.colorScheme.surfaceContainerHighest,
                borderRadius: BorderRadius.circular(20),
              ),
              child: SelectableText(turn.user),
            ),
          ),
          const SizedBox(height: 16),
          if (turn.assistant.isNotEmpty) SelectableText(turn.assistant),
          if (status != null)
            Semantics(
              liveRegion: true,
              child: Text(status, style: theme.textTheme.bodySmall),
            ),
        ],
      ),
    );
  }
}
