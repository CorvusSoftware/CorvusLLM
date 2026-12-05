// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';

class ModelImport {
  const ModelImport(this.path, this.checksum, this.license);
  final String path;
  final String checksum;
  final String license;
}

Future<ModelImport?> showModelImport(BuildContext context) =>
    showDialog<ModelImport>(context: context,
        builder: (context) => const _ModelImportDialog());

class _ModelImportDialog extends StatefulWidget {
  const _ModelImportDialog();

  @override
  State<_ModelImportDialog> createState() => _ModelImportState();
}

class _ModelImportState extends State<_ModelImportDialog> {
  final _path = TextEditingController();
  final _checksum = TextEditingController();
  final _license = TextEditingController();

  @override
  void dispose() {
    _path.dispose();
    _checksum.dispose();
    _license.dispose();
    super.dispose();
  }

  bool get _valid => _path.text.startsWith('/') &&
      _path.text.endsWith('.gguf') &&
      RegExp(r'^[0-9a-fA-F]{64}$').hasMatch(_checksum.text) &&
      _license.text.trim().isNotEmpty;

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return AlertDialog(
      title: Text(strings.modelImport),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(strings.modelImportDetail),
            TextField(key: const Key('gguf-path'), controller: _path,
                decoration: InputDecoration(labelText: strings.modelPath),
                autocorrect: false, onChanged: (_) => setState(() {})),
            TextField(key: const Key('gguf-checksum'), controller: _checksum,
                decoration: InputDecoration(labelText: strings.modelChecksum),
                autocorrect: false, maxLength: 64,
                onChanged: (_) => setState(() {})),
            TextField(key: const Key('gguf-license'), controller: _license,
                decoration: InputDecoration(labelText: strings.modelLicense),
                maxLength: 512, onChanged: (_) => setState(() {})),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context),
            child: Text(strings.close)),
        FilledButton(
          onPressed: _valid ? () => Navigator.pop(context,
              ModelImport(_path.text, _checksum.text, _license.text)) : null,
          child: Text(strings.modelImport),
        ),
      ],
    );
  }
}
