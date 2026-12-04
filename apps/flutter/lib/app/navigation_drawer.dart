// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../l10n/generated/app_localizations.dart';
import 'destination.dart';

class CorvusNavigationDrawer extends StatelessWidget {
  const CorvusNavigationDrawer({
    super.key,
    required this.selected,
    required this.onSelected,
    this.onHistory,
  });

  final Destination selected;
  final ValueChanged<Destination> onSelected;
  final VoidCallback? onHistory;

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return Drawer(
      child: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(12),
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 16, 16, 24),
              child: Text(
                strings.appName,
                style: Theme.of(context).textTheme.titleLarge,
              ),
            ),
            for (final destination in Destination.values)
              ListTile(
                leading: Icon(destination.icon),
                title: Text(destination.label(strings)),
                selected: selected == destination,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(14),
                ),
                onTap: () => onSelected(destination),
              ),
            if (onHistory != null)
              ListTile(
                leading: const Icon(Icons.history),
                title: Text(strings.historyTitle),
                onTap: onHistory,
              ),
          ],
        ),
      ),
    );
  }
}
