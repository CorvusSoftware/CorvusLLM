// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:math';

import 'package:flutter/material.dart';

import '../../l10n/generated/app_localizations.dart';
import 'history_repository.dart';

Future<HistoryArchive?> showHistoryDialog(
  BuildContext context,
  HistoryRepository repository,
  List<HistoryTurn> current,
) =>
    showDialog<HistoryArchive>(
      context: context,
      barrierDismissible: false,
      builder: (context) => _HistoryDialog(repository: repository, current: current),
    );

class _HistoryDialog extends StatefulWidget {
  const _HistoryDialog({required this.repository, required this.current});

  final HistoryRepository repository;
  final List<HistoryTurn> current;

  @override
  State<_HistoryDialog> createState() => _HistoryDialogState();
}

class _HistoryDialogState extends State<_HistoryDialog> {
  List<String> _ids = [];
  bool _busy = false;
  bool _confirming = false;
  bool _failed = false;
  bool _saved = false;

  @override
  void initState() {
    super.initState();
    _operate(_refresh);
  }

  Future<void> _refresh() async {
    final ids = await widget.repository.listIds();
    if (mounted) setState(() => _ids = ids.reversed.toList());
  }

  Future<void> _operate(Future<void> Function() action) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _failed = false;
    });
    try {
      await action();
    } catch (_) {
      if (mounted) setState(() => _failed = true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<bool> _confirm(String title, String detail, String action) async {
    final strings = AppLocalizations.of(context)!;
    // Keep the underlying actions locked, but do not animate an I/O
    // progress indicator while waiting for the user's decision.
    setState(() => _confirming = true);
    try {
      return await showDialog<bool>(
            context: context,
            builder: (context) => AlertDialog(
              title: Text(title),
              content: Text(detail),
              actions: [
                TextButton(onPressed: () => Navigator.pop(context, false),
                    child: Text(strings.close)),
                FilledButton(onPressed: () => Navigator.pop(context, true),
                    child: Text(action)),
              ],
            ),
          ) ??
          false;
    } finally {
      if (mounted) setState(() => _confirming = false);
    }
  }

  Future<void> _save() => _operate(() async {
        final random = Random.secure();
        final suffix = List.generate(16, (_) =>
            random.nextInt(256).toRadixString(16).padLeft(2, '0')).join();
        final id = 'chat-${DateTime.now().millisecondsSinceEpoch}-$suffix';
        await widget.repository.save(id, widget.current);
        if (mounted) setState(() => _saved = true);
        await _refresh();
      });

  Future<void> _open(String id) => _operate(() async {
        final strings = AppLocalizations.of(context)!;
        if (!await _confirm(strings.historyOpen, strings.historyOpenWarning,
            strings.historyOpen)) return;
        if (!mounted) return;
        final archive = await widget.repository.load(id);
        if (mounted) Navigator.of(context).pop(archive);
      });

  Future<void> _delete(String id) => _operate(() async {
        final strings = AppLocalizations.of(context)!;
        if (!await _confirm(strings.historyDelete, strings.historyDeleteWarning,
            strings.historyDelete)) return;
        if (!mounted) return;
        final archive = await widget.repository.load(id);
        await widget.repository.delete(id, archive.revision);
        await _refresh();
      });

  String _label(String id) {
    final match = RegExp(r'^chat-(\d{13})-[0-9a-f]{32}$').firstMatch(id);
    if (match == null) return id;
    final date = DateTime.fromMillisecondsSinceEpoch(int.parse(match.group(1)!));
    final locale = MaterialLocalizations.of(context);
    return '${locale.formatShortDate(date)} · ${locale.formatTimeOfDay(TimeOfDay.fromDateTime(date))} · ${id.substring(id.length - 6)}';
  }

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context)!;
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(strings.historyTitle),
        content: SizedBox(
          width: 420,
          height: 340,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(strings.historyDetail),
              const SizedBox(height: 8),
              FilledButton.tonal(
                onPressed: _busy || _saved || widget.current.isEmpty ? null : _save,
                child: Text(_saved ? strings.historySaved : strings.historySave),
              ),
              if (_failed) Text(strings.historyError),
              if (_busy && !_confirming) const LinearProgressIndicator(),
              Expanded(
                child: _ids.isEmpty && !_busy
                    ? Center(child: Text(strings.historyEmpty))
                    : ListView.builder(
                        itemCount: _ids.length,
                        itemBuilder: (context, index) {
                          final id = _ids[index];
                          return ListTile(
                            key: ValueKey(id),
                            title: Text(_label(id)),
                            onTap: _busy ? null : () => _open(id),
                            trailing: IconButton(
                              tooltip: strings.historyDelete,
                              onPressed: _busy ? null : () => _delete(id),
                              icon: const Icon(Icons.delete_outline),
                            ),
                          );
                        },
                      ),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(onPressed: _busy ? null : () => Navigator.pop(context),
              child: Text(strings.close)),
        ],
      ),
    );
  }
}
