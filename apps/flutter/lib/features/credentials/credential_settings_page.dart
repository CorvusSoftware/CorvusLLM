// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import '../chat/local_protocol.dart';
import '../chat/local_engine.dart';
import '../chat/provider_picker.dart';
import 'credential_repository.dart';

class CredentialSettingsPage extends StatefulWidget {
  const CredentialSettingsPage({super.key, required this.repository});
  final CredentialRepository repository;

  @override
  State<CredentialSettingsPage> createState() => _CredentialSettingsState();
}

class _CredentialSettingsState extends State<CredentialSettingsPage> {
  final _key = TextEditingController();
  bool _busy = false;
  CloudProvider _provider = CloudProvider.openai;
  bool? _success;

  @override
  void dispose() {
    _key.dispose();
    super.dispose();
  }

  Future<void> _operate(Future<void> Function() action) async {
    if (_busy) return;
    setState(() { _busy = true; _success = null; });
    try {
      await action();
      if (mounted) setState(() => _success = true);
    } catch (_) {
      if (mounted) setState(() => _success = false);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _save() async {
    final key = _key.text;
    if (!validApiKey(key)) return;
    final provider = _provider;
    _key.clear();
    await _operate(() => widget.repository.save(provider, key));
  }

  Future<void> _delete() async {
    final strings = AppLocalizations.of(context)!;
    final provider = _provider;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(strings.vaultDelete),
        content: Text(switch (provider) {
          CloudProvider.openai => strings.vaultDeleteDetail,
          CloudProvider.mistral => strings.mistralVaultDeleteDetail,
          CloudProvider.anthropic => strings.anthropicVaultDeleteDetail,
          CloudProvider.gemini => strings.geminiVaultDeleteDetail,
          CloudProvider.deepseek => strings.deepseekVaultDeleteDetail,
          CloudProvider.xai => strings.xaiVaultDeleteDetail,
          CloudProvider.openrouter => strings.openrouterVaultDeleteDetail,
        }),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false),
              child: Text(strings.close)),
          FilledButton(onPressed: () => Navigator.pop(context, true),
              child: Text(strings.vaultDelete)),
        ],
      ),
    );
    if (!mounted || confirmed != true) return;
    _key.clear();
    await _operate(() => widget.repository.delete(provider));
  }

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return PopScope(
      canPop: !_busy,
      child: Scaffold(
        appBar: AppBar(title: Text(strings.vaultTitle)),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.all(24),
            children: [
              Text(strings.vaultDetail),
              ProviderPicker(
                provider: _provider,
                onChanged: _busy ? null : (provider) => setState(() {
                  _provider = provider;
                  _key.clear();
                  _success = null;
                }),
              ),
              const SizedBox(height: 16),
              TextField(
                key: Key('vault-${_provider.name}-key'),
                controller: _key,
                obscureText: true,
                autocorrect: false,
                enableSuggestions: false,
                maxLength: 4096,
                enabled: !_busy,
                decoration: InputDecoration(labelText: switch (_provider) {
                  CloudProvider.openai => strings.vaultKey,
                  CloudProvider.mistral => strings.mistralVaultKey,
                  CloudProvider.anthropic => strings.anthropicVaultKey,
                  CloudProvider.gemini => strings.geminiVaultKey,
                  CloudProvider.deepseek => strings.deepseekVaultKey,
                  CloudProvider.xai => strings.xaiVaultKey,
                  CloudProvider.openrouter => strings.openrouterVaultKey,
                }),
                onChanged: (_) => setState(() {}),
              ),
              FilledButton(
                onPressed: !_busy && validApiKey(_key.text) ? _save : null,
                child: Text(strings.vaultSave),
              ),
              TextButton(onPressed: _busy ? null : _delete,
                  child: Text(strings.vaultDelete)),
              if (_busy) const LinearProgressIndicator(),
              if (_success != null)
                Semantics(liveRegion: true, child: Text(
                  _success! ? strings.vaultDone : strings.vaultError,
                )),
            ],
          ),
        ),
      ),
    );
  }
}
