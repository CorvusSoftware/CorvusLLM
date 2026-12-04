// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'local_engine.dart';
import 'local_protocol.dart';

/// Explicit developer configuration only; never derived from model output.
LocalEngine? configuredLocalEngine() {
  if (!Platform.isLinux) return null;
  final env = Platform.environment;
  final runner = env['CORVUS_LOCAL_RUNNER'];
  final model = env['CORVUS_LOCAL_MODEL'];
  final library = env['CORVUS_LLAMA_LIB_DIR'];
  if (runner == null || model == null || library == null) return null;
  if (![runner, model, library].every((path) => path.startsWith('/')) ||
      !model.endsWith('.gguf') ||
      !File(runner).existsSync() ||
      !File(model).existsSync() ||
      !File('$library/libcorvus_llama.so').existsSync()) {
    return null;
  }
  return LocalProcessEngine(runner, model, library);
}

class LocalProcessEngine implements LocalEngine {
  LocalProcessEngine(this._runner, this._model, this._library);

  final String _runner;
  final String _model;
  final String _library;

  @override
  Stream<EngineEvent> generate(String prompt) {
    final run = _LocalRun(_runner, _model, _library, prompt);
    return run.events;
  }
}

class _LocalRun {
  _LocalRun(this.runner, this.model, this.library, this.prompt) {
    _events = StreamController<EngineEvent>(
      onListen: () => unawaited(_run()),
      onCancel: _cancel,
    );
  }

  final String runner;
  final String model;
  final String library;
  final String prompt;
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
      final input = utf8.encode(prompt);
      if (input.length > maxPromptBytes || prompt.trim().isEmpty) {
        throw const FormatException('Invalid prompt');
      }
      final process = await Process.start(
        runner,
        [model],
        runInShell: false,
        includeParentEnvironment: false,
        environment: {'LD_LIBRARY_PATH': library},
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
