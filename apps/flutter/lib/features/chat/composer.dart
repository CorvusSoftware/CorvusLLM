// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';

class Composer extends StatelessWidget {
  const Composer({super.key, required this.controller});

  final TextEditingController controller;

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
              suffixIcon: IconButton(
                tooltip: strings.send,
                onPressed: null,
                icon: const Icon(Icons.arrow_upward),
              ),
            ),
          ),
          const SizedBox(height: 8),
          Text(
            strings.noModel,
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.bodySmall,
          ),
        ],
      ),
    );
  }
}
