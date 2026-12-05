// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';
import 'dart:io';

import '../chat/cloud_process.dart';
import '../chat/local_engine.dart';
import '../chat/local_protocol.dart';
import '../process/json_worker.dart';
import 'credential_repository.dart';

CredentialRepository? configuredCredentialRepository() {
  if (!Platform.isLinux) return null;
  final env = Platform.environment;
  final runner = env['CORVUS_CREDENTIALS_RUNNER'];
  final cloud = env['CORVUS_CLOUD_RUNNER'];
  final bus = env['DBUS_SESSION_BUS_ADDRESS'];
  if (runner == null || cloud == null || bus == null ||
      !runner.startsWith('/') || !cloud.startsWith('/') ||
      !File(runner).existsSync() || !File(cloud).existsSync() ||
      !validLocalBus(bus)) return null;
  return _CredentialProcess(runner, cloud, bus);
}

bool validLocalBus(String value) =>
    (value.startsWith('unix:path=') || value.startsWith('unix:abstract=')) &&
    utf8.encode(value).length <= 4096 &&
    !value.contains(';') &&
    value.codeUnits.every((unit) => unit >= 32 && unit != 127);

class _CredentialProcess implements CredentialRepository {
  _CredentialProcess(this._runner, this._cloud, this._bus);

  final String _runner;
  final String _cloud;
  final String _bus;

  Future<void> _request(CloudProvider provider, String op, [String? key]) async {
    final input = utf8.encode(jsonEncode({
      'v': 1, 'provider': provider.name, 'confirmed': true, 'op': op,
      if (key != null) 'key': key,
    }));
    final result = await runJsonWorker(_runner, const [], input,
        {'DBUS_SESSION_BUS_ADDRESS': _bus},
        timeout: const Duration(seconds: 30));
    if (result.length != 2) throw const FormatException('Invalid vault response');
  }

  @override
  Future<void> save(CloudProvider provider, String key) async {
    if (!validApiKey(key)) throw const FormatException('Invalid credential');
    await _request(provider, 'save', key);
  }

  @override
  Future<void> delete(CloudProvider provider) => _request(provider, 'delete');

  @override
  ChatEngine authorize(CloudProvider provider, String model) =>
      savedCloudEngine(_cloud, provider, model, _bus);
}
