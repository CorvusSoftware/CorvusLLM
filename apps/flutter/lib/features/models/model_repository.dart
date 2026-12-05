// SPDX-License-Identifier: AGPL-3.0-only

import '../chat/local_engine.dart';

class RegisteredModel {
  const RegisteredModel(this.id, this.bytes, this.license);

  final String id;
  final int bytes;
  final String license;
}

class ModelRegistry {
  ModelRegistry(List<RegisteredModel> models, this.preferred)
      : models = List.unmodifiable(models);

  final List<RegisteredModel> models;
  final String? preferred;
}

bool validGgufId(String id) =>
    RegExp(r'^gguf:[0-9a-f]{64}$').hasMatch(id);

abstract interface class ModelRepository {
  Future<ModelRegistry> list();
  Future<void> importGguf(String path, String checksum, String license);
  /// Fresh verification is required; the returned engine rechecks on each send.
  Future<LocalEngine> select(String id);
}
