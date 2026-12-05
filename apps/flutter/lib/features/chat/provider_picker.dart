// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'local_engine.dart';

class ProviderPicker extends StatelessWidget {
  const ProviderPicker({super.key, required this.provider, this.onChanged});

  final CloudProvider provider;
  final ValueChanged<CloudProvider>? onChanged;

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return DropdownButton<CloudProvider>(
      key: const Key('cloud-provider'),
      value: provider,
      isExpanded: true,
      items: [
        DropdownMenuItem(value: CloudProvider.openai, child: Text(strings.providerOpenAi)),
        DropdownMenuItem(value: CloudProvider.mistral, child: Text(strings.providerMistral)),
        DropdownMenuItem(value: CloudProvider.anthropic, child: Text(strings.providerAnthropic)),
        DropdownMenuItem(value: CloudProvider.gemini, child: Text(strings.providerGemini)),
        DropdownMenuItem(value: CloudProvider.deepseek, child: Text(strings.providerDeepSeek)),
        DropdownMenuItem(value: CloudProvider.xai, child: Text(strings.providerXai)),
        DropdownMenuItem(
          value: CloudProvider.openrouter,
          child: Text(strings.providerOpenrouter),
        ),
      ],
      onChanged: onChanged == null ? null : (value) {
        if (value != null) onChanged!(value);
      },
    );
  }
}
