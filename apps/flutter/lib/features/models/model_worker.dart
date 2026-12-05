// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';
import 'dart:convert';
import 'dart:io';

/// Bounded, one-shot JSON process. Native stderr is untrusted and discarded.
Future<Map<String, dynamic>> runModelWorker(
  String runner,
  List<String> arguments,
  List<int> input,
  Map<String, String> environment,
) async {
  if (input.length > 16 * 1024) {
    throw const FormatException('Catalog request limit');
  }
  final process = await Process.start(runner, arguments,
      runInShell: false, includeParentEnvironment: false, environment: environment);
  var timedOut = false;
  final timer = Timer(const Duration(seconds: 120), () {
    timedOut = true;
    process.kill(ProcessSignal.sigkill);
  });
  try {
    final results = await Future.wait<Object?>([
      _write(process, input),
      _read(process),
      process.stderr.drain<void>().then<Object?>((_) => null),
      process.exitCode,
    ]);
    if (timedOut || results[3] != 0) {
      throw const FormatException('Model worker failure');
    }
    final value = jsonDecode(utf8.decode(results[1]! as List<int>));
    if (value is! Map<String, dynamic> || value['v'] != 1 || value['ok'] != true) {
      throw const FormatException('Model request failed');
    }
    return value;
  } finally {
    timer.cancel();
  }
}

Future<Object?> _write(Process process, List<int> input) async {
  if (input.isNotEmpty) {
    process.stdin.add(input);
    await process.stdin.flush();
  }
  await process.stdin.close();
  return null;
}

Future<List<int>> _read(Process process) async {
  final bytes = <int>[];
  await for (final chunk in process.stdout) {
    if (bytes.length + chunk.length > 1024 * 1024) {
      process.kill(ProcessSignal.sigkill);
      throw const FormatException('Catalog output limit');
    }
    bytes.addAll(chunk);
  }
  return bytes;
}
