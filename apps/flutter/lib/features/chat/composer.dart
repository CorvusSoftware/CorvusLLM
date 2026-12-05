// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'chat_session.dart';
import 'cloud_consent_dialog.dart';
import '../credentials/credential_repository.dart';
import 'local_engine.dart';

class Composer extends StatelessWidget {
  const Composer({super.key, required this.controller, required this.session, this.cloudFactory, this.credentials});

  final TextEditingController controller;
  final ChatSession session;
  final CloudEngineFactory? cloudFactory;
  final CredentialRepository? credentials;

  Future<void> _send(BuildContext context) async {
    final prompt = controller.text;
    if (!session.canSend) return;
    if (session.cloudSelected) {
      final factory = cloudFactory;
      if (factory == null) return;
      final authorized = await confirmCloudSend(context, prompt, factory, credentials: credentials);
      if (!context.mounted || authorized == null || controller.text != prompt ||
          !session.cloudSelected) return;
      if (session.send(prompt, authorizedCloud: authorized)) controller.clear();
    } else if (session.send(prompt)) {
      controller.clear();
    }
  }

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 12),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          TextField(
            controller: controller,
            minLines: 1,
            maxLines: 3,
            decoration: InputDecoration(
              hintText: strings.draftHint,
              suffixIcon: ValueListenableBuilder<TextEditingValue>(
                valueListenable: controller,
                builder: (context, value, _) => IconButton(
                  tooltip: session.busy ? strings.stop : strings.send,
                  onPressed: session.busy
                      ? session.cancel
                      : session.canSend && value.text.trim().isNotEmpty
                          ? () => _send(context)
                          : null,
                  icon: Icon(session.busy ? Icons.stop : Icons.arrow_upward),
                ),
              ),
            ),
          ),
          const SizedBox(height: 8),
          Text(
            session.cloudSelected
                ? strings.cloudConfigured
                : session.engine != null ? strings.localConfigured : strings.noModel,
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.bodySmall,
          ),
        ],
      ),
    );
  }
}
