// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'chat_history.dart';
import 'chat_session.dart';
import 'composer.dart';
import '../credentials/credential_repository.dart';
import 'local_engine.dart';

class ChatPage extends StatelessWidget {
  const ChatPage({super.key, required this.controller, required this.session, this.cloudFactory, this.credentials});

  final TextEditingController controller;
  final ChatSession session;
  final CloudEngineFactory? cloudFactory;
  final CredentialRepository? credentials;

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return SafeArea(
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 720),
          child: ListenableBuilder(
            listenable: session,
            builder: (context, _) => Column(
              children: [
                Expanded(
                  child: session.turns.isEmpty
                      ? Center(
                          child: SingleChildScrollView(
                            padding: const EdgeInsets.all(24),
                            child: Text(
                              strings.greeting,
                              textAlign: TextAlign.center,
                              style: Theme.of(context).textTheme.headlineSmall,
                            ),
                          ),
                        )
                      : ChatHistory(turns: session.turns),
                ),
                Composer(controller: controller, session: session, cloudFactory: cloudFactory, credentials: credentials),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
