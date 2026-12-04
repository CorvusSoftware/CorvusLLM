// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'local_engine.dart';
import 'local_protocol.dart';

Future<ChatEngine?> confirmCloudSend(
  BuildContext context,
  String prompt,
  CloudEngineFactory factory,
) =>
    showDialog<ChatEngine>(
      context: context,
      builder: (context) => _ConsentDialog(prompt: prompt, factory: factory),
    );

class _ConsentDialog extends StatefulWidget {
  const _ConsentDialog({required this.prompt, required this.factory});

  final String prompt;
  final CloudEngineFactory factory;

  @override
  State<_ConsentDialog> createState() => _ConsentDialogState();
}

class _ConsentDialogState extends State<_ConsentDialog> {
  final _model = TextEditingController();
  final _key = TextEditingController();

  @override
  void dispose() {
    _key.dispose();
    _model.dispose();
    super.dispose();
  }

  void _confirm() {
    final engine = widget.factory(_model.text, _key.text);
    _key.clear();
    Navigator.of(context).pop(engine);
  }

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return AlertDialog(
      title: Text(strings.cloudConsentTitle),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(strings.cloudConsentDetail),
            const SizedBox(height: 12),
            Text(widget.prompt),
            const SizedBox(height: 16),
            TextField(
              key: const Key('cloud-model'),
              controller: _model,
              decoration: InputDecoration(labelText: strings.cloudModelId),
              autocorrect: false,
              enableSuggestions: false,
              maxLength: 128,
              onChanged: (_) => setState(() {}),
            ),
            TextField(
              key: const Key('cloud-key'),
              controller: _key,
              decoration: InputDecoration(labelText: strings.cloudKey),
              obscureText: true,
              autocorrect: false,
              enableSuggestions: false,
              maxLength: 4096,
              onChanged: (_) => setState(() {}),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () {
            _key.clear();
            Navigator.of(context).pop();
          },
          child: Text(strings.close),
        ),
        FilledButton(
          onPressed: validCloudInput(_model.text, _key.text) ? _confirm : null,
          child: Text(strings.cloudConfirm),
        ),
      ],
    );
  }
}
