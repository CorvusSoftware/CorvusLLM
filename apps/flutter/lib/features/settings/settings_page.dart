// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import '../credentials/credential_repository.dart';
import '../credentials/credential_settings_page.dart';

class SettingsPage extends StatelessWidget {
  const SettingsPage({
    super.key,
    required this.locale,
    required this.themeMode,
    required this.onLocaleChanged,
    required this.onThemeChanged,
    this.credentials,
  });

  final CredentialRepository? credentials;
  final Locale? locale;
  final ThemeMode themeMode;
  final ValueChanged<Locale?> onLocaleChanged;
  final ValueChanged<ThemeMode> onThemeChanged;

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Text(strings.language, style: Theme.of(context).textTheme.titleMedium),
        const SizedBox(height: 8),
        DropdownButton<String>(
          isExpanded: true,
          value: locale?.languageCode ?? '',
          items: [
            DropdownMenuItem(value: '', child: Text(strings.system)),
            DropdownMenuItem(value: 'en', child: Text(strings.english)),
            DropdownMenuItem(value: 'fr', child: Text(strings.french)),
          ],
          onChanged: (value) {
            if (value != null) {
              onLocaleChanged(value.isEmpty ? null : Locale(value));
            }
          },
        ),
        const SizedBox(height: 24),
        Text(strings.appearance, style: Theme.of(context).textTheme.titleMedium),
        const SizedBox(height: 8),
        DropdownButton<ThemeMode>(
          isExpanded: true,
          value: themeMode,
          items: [
            DropdownMenuItem(value: ThemeMode.system, child: Text(strings.system)),
            DropdownMenuItem(value: ThemeMode.light, child: Text(strings.light)),
            DropdownMenuItem(value: ThemeMode.dark, child: Text(strings.dark)),
          ],
          onChanged: (mode) {
            if (mode != null) {
              onThemeChanged(mode);
            }
          },
        ),
        if (credentials != null) ...[
          const SizedBox(height: 24),
          ListTile(
            leading: const Icon(Icons.key),
            title: Text(strings.vaultTitle),
            onTap: () => Navigator.of(context).push<void>(MaterialPageRoute(
              builder: (_) => CredentialSettingsPage(repository: credentials!),
            )),
          ),
        ],
      ],
    );
  }
}
