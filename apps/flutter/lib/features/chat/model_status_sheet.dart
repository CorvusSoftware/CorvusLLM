// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';

Future<bool?> showModelStatusSheet(
  BuildContext context, {
  required bool configured,
  bool cloudAvailable = false,
  bool cloudSelected = false,
  ValueChanged<bool>? onSelection,
  bool canManage = false,
  String? localModelId,
}) {
  final strings = AppLocalizations.of(context)!;
  return showModalBottomSheet<bool>(
    context: context,
    showDragHandle: true,
    builder: (context) => SafeArea(
      child: SingleChildScrollView(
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
            if (cloudAvailable) ...[
              ListTile(
                title: Text(strings.localMode),
                leading: Icon(cloudSelected ? Icons.radio_button_unchecked : Icons.radio_button_checked),
                onTap: onSelection == null ? null : () {
                  onSelection(false);
                  Navigator.of(context).pop();
                },
              ),
              ListTile(
                title: Text(strings.cloudMode),
                leading: Icon(cloudSelected ? Icons.radio_button_checked : Icons.radio_button_unchecked),
                onTap: onSelection == null ? null : () {
                  onSelection(true);
                  Navigator.of(context).pop();
                },
              ),
            ],
            Text(cloudSelected ? strings.cloudConfigured : configured ? strings.localConfigured : strings.noModel),
            if (!cloudSelected && localModelId != null)
              SelectableText(localModelId),
            const SizedBox(height: 8),
            Text(cloudSelected ? strings.cloudProviderDetail : configured ? strings.localDetail : strings.modelDetail),
            const SizedBox(height: 16),
            if (canManage)
              ListTile(
                leading: const Icon(Icons.storage),
                title: Text(strings.modelManager),
                onTap: () => Navigator.of(context).pop(true),
              ),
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
    ),
  );
}
