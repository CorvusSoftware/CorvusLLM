// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';

Future<void> showModelStatusSheet(BuildContext context, {required bool configured}) {
  final strings = AppLocalizations.of(context)!;
  return showModalBottomSheet<void>(
    context: context,
    showDragHandle: true,
    builder: (context) => SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(24, 0, 24, 24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              strings.modelStatus,
              style: Theme.of(context).textTheme.titleLarge,
            ),
            const SizedBox(height: 16),
            Text(configured ? strings.localConfigured : strings.noModel),
            const SizedBox(height: 8),
            Text(configured ? strings.localDetail : strings.modelDetail),
            const SizedBox(height: 16),
            Align(
              alignment: AlignmentDirectional.centerEnd,
              child: TextButton(
                onPressed: () => Navigator.of(context).pop(),
                child: Text(strings.close),
              ),
            ),
          ],
        ),
      ),
    ),
  );
}
