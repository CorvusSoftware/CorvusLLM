// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../l10n/generated/app_localizations.dart';

enum Destination { chat, companion, work, settings }

extension DestinationPresentation on Destination {
  String label(AppLocalizations strings) => switch (this) {
        Destination.chat => strings.chat,
        Destination.companion => strings.companion,
        Destination.work => strings.work,
        Destination.settings => strings.settings,
      };

  IconData get icon => switch (this) {
        Destination.chat => Icons.chat_bubble_outline,
        Destination.companion => Icons.auto_awesome_outlined,
        Destination.work => Icons.work_outline,
        Destination.settings => Icons.settings_outlined,
      };
}
