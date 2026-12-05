// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import '../chat/local_engine.dart';
import 'model_import_form.dart';
import 'model_repository.dart';

class ModelManagerPage extends StatefulWidget {
  const ModelManagerPage({super.key, required this.repository});
  final ModelRepository repository;

  @override
  State<ModelManagerPage> createState() => _ModelManagerState();
}

class _ModelManagerState extends State<ModelManagerPage> {
  ModelRegistry? _registry;
  bool _busy = false;
  bool _failed = false;

  @override
  void initState() {
    super.initState();
    _operate(_refresh);
  }

  Future<void> _refresh() async {
    final registry = await widget.repository.list();
    if (mounted) setState(() => _registry = registry);
  }

  Future<void> _operate(Future<void> Function() action) async {
    if (_busy) return;
    setState(() { _busy = true; _failed = false; });
    try {
      await action();
    } catch (_) {
      if (mounted) setState(() => _failed = true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _import() async {
    final request = await showModelImport(context);
    if (!mounted || request == null) return;
    await _operate(() async {
      await widget.repository.importGguf(request.path, request.checksum, request.license);
      await _refresh();
    });
  }

  Future<void> _select(String id) => _operate(() async {
    final engine = await widget.repository.select(id);
    if (mounted) Navigator.of(context).pop<LocalEngine>(engine);
  });

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    final registry = _registry;
    return PopScope(
      canPop: !_busy,
      child: Scaffold(
        appBar: AppBar(title: Text(strings.modelManager)),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              Text(strings.modelManagerDetail),
              const SizedBox(height: 12),
              FilledButton.tonal(onPressed: _busy ? null : _import,
                  child: Text(strings.modelImport)),
              TextButton(onPressed: _busy ? null : () => _operate(_refresh),
                  child: Text(strings.modelRefresh)),
              if (_busy) const LinearProgressIndicator(),
              if (_failed) Text(strings.modelOperationError),
              if (registry != null && registry.models.isEmpty)
                Text(strings.modelEmpty),
              if (registry != null)
                for (final model in registry.models)
                  ListTile(
                    key: ValueKey(model.id),
                    title: Text(model.id),
                    subtitle: Text(
                      '${model.license}\n${MaterialLocalizations.of(context).formatDecimal(model.bytes)} B\n'
                      '${registry.preferred == model.id ? strings.modelPreferred : strings.modelUnverified}',
                    ),
                    trailing: IconButton(
                      tooltip: strings.modelVerifySelect,
                      onPressed: _busy ? null : () => _select(model.id),
                      icon: const Icon(Icons.check_circle_outline),
                    ),
                  ),
            ],
          ),
        ),
      ),
    );
  }
}
