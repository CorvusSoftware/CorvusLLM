// SPDX-License-Identifier: AGPL-3.0-only

import '../chat/local_engine.dart';

/// Write-only management from the UI; a saved key never returns to Dart.
abstract interface class CredentialRepository {
  Future<void> save(CloudProvider provider, String key);
  Future<void> delete(CloudProvider provider);
  ChatEngine authorize(CloudProvider provider, String model);
}
