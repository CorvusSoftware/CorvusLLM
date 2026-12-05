// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import '../credentials/credential_repository.dart';
import 'local_engine.dart';
import 'provider_picker.dart';
import 'local_protocol.dart';

Future<ChatEngine?> confirmCloudSend(
  BuildContext context,
  String prompt,
  CloudEngineFactory factory, {
  CredentialRepository? credentials,
}) =>
    showDialog<ChatEngine>(
      context: context,
      builder: (context) => _ConsentDialog(prompt: prompt, factory: factory, credentials: credentials),
    );

class _ConsentDialog extends StatefulWidget {
  const _ConsentDialog({required this.prompt, required this.factory, this.credentials});

  final String prompt;
  final CloudEngineFactory factory;
  final CredentialRepository? credentials;

  @override
  State<_ConsentDialog> createState() => _ConsentDialogState();
}

class _ConsentDialogState extends State<_ConsentDialog> {
  final _model = TextEditingController();
  final _key = TextEditingController();
  bool _useVault = false;
  CloudProvider _provider = CloudProvider.openai;

  @override
  void dispose() {
    _key.dispose();
    _model.dispose();
    super.dispose();
  }

  void _confirm() {
    final engine = _useVault
        ? widget.credentials!.authorize(_provider, _model.text)
        : widget.factory(_provider, _model.text, _key.text);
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
            ProviderPicker(
              provider: _provider,
              onChanged: (provider) => setState(() {
                _provider = provider;
                _model.clear();
                _key.clear();
                _useVault = false;
              }),
            ),
            Text(switch (_provider) {
              CloudProvider.openai => strings.cloudConsentDetail,
              CloudProvider.mistral => strings.mistralConsentDetail,
              CloudProvider.anthropic => strings.anthropicConsentDetail,
              CloudProvider.gemini => strings.geminiConsentDetail,
              CloudProvider.deepseek => strings.deepseekConsentDetail,
              CloudProvider.xai => strings.xaiConsentDetail,
              CloudProvider.openrouter => strings.openrouterConsentDetail,
            }),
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
            if (widget.credentials != null)
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(strings.vaultUseSaved),
                value: _useVault,
                onChanged: (value) => setState(() {
                  _key.clear();
                  _useVault = value ?? false;
                }),
              ),
            if (!_useVault) TextField(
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
          onPressed: validCloudModel(_model.text, provider: _provider) &&
              (_useVault || validApiKey(_key.text)) ? _confirm : null,
          child: Text(strings.cloudConfirm),
        ),
      ],
    );
  }
}
