// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'local_engine.dart';
import 'local_protocol.dart';

class ProcessRun {
  ProcessRun(this.runner, this.arguments, this.environment, this.input) {
    _events = StreamController<EngineEvent>(
      onListen: () => unawaited(_run()),
      onCancel: _cancel,
    );
  }

  final String runner;
  final List<String> arguments;
  final Map<String, String> environment;
  final List<int> input;
  late final StreamController<EngineEvent> _events;
  final _finished = Completer<void>();
  Process? _process;
  bool _cancelled = false;
  bool _timedOut = false;

  Stream<EngineEvent> get events => _events.stream;

  Future<void> _cancel() {
    _cancelled = true;
    _process?.kill(ProcessSignal.sigkill);
    return _finished.future;
  }

  Future<void> _run() async {
    Timer? timer;
    Future<void>? stderr;
    try {
      final process = await Process.start(
        runner,
        arguments,
        runInShell: false,
        includeParentEnvironment: false,
        environment: environment,
      );
      _process = process;
      stderr = process.stderr.drain<void>().catchError((Object _) {});
      if (_cancelled) {
        process.kill(ProcessSignal.sigkill);
        // Drain both pipes even when cancellation won the launch race.
        await process.stdout.drain<void>();
        return;
      }
      timer = Timer(const Duration(seconds: 120), () {
        _timedOut = true;
        process.kill(ProcessSignal.sigkill);
      });
      process.stdin.add(input);
      await process.stdin.flush();
      input.fillRange(0, input.length, 0);
      await process.stdin.close();
      final terminal = await _readOutput(process.stdout);
      final exitCode = await process.exitCode;
      _process = null;
      if (exitCode != 0 || _timedOut || terminal == null) {
        throw const FormatException('Incomplete generation');
      }
      if (!_cancelled) _events.add(terminal);
    } catch (_) {
      if (!_cancelled) _events.add(const EngineEvent(EngineEventType.error));
    } finally {
      input.fillRange(0, input.length, 0);
      timer?.cancel();
      try {
        final process = _process;
        if (process != null) {
          process.kill(ProcessSignal.sigkill);
          await process.exitCode;
        }
        await stderr;
      } finally {
        _finished.complete();
        unawaited(_events.close());
      }
    }
  }

  Future<EngineEvent?> _readOutput(Stream<List<int>> stdout) async {
    EngineEvent? terminal;
    var outputBytes = 0;
    final lines = boundWire(stdout)
        .transform(utf8.decoder)
        .transform(const LineSplitter());
    await for (final line in lines) {
      if (_cancelled) continue;
      if (terminal != null) throw const FormatException('Late event');
      final event = parseLocalEvent(line);
      if (event.type == EngineEventType.delta) {
        outputBytes += utf8.encode(event.text).length;
        if (outputBytes > maxOutputBytes) {
          throw const FormatException('Output limit');
        }
        _events.add(event);
      } else {
        terminal = event;
      }
    }
    return terminal;
  }
}
