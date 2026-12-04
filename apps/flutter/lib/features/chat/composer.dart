// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'chat_session.dart';

class Composer extends StatelessWidget {
  const Composer({super.key, required this.controller, required this.session});

  final TextEditingController controller;
  final ChatSession session;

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
                          ? () {
                              if (session.send(controller.text)) {
                                controller.clear();
                              }
                            }
                          : null,
                  icon: Icon(session.busy ? Icons.stop : Icons.arrow_upward),
                ),
              ),
            ),
          ),
          const SizedBox(height: 8),
          Text(
            session.engine != null ? strings.localConfigured : strings.noModel,
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.bodySmall,
          ),
        ],
      ),
    );
  }
}
