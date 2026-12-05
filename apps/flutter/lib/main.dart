// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter/material.dart';

import 'app/corvus_app.dart';
import 'features/chat/local_process_stub.dart'
    if (dart.library.io) 'features/chat/local_process.dart';

import 'features/chat/cloud_process_stub.dart'
    if (dart.library.io) 'features/chat/cloud_process.dart';

import 'features/history/history_process_stub.dart'
    if (dart.library.io) 'features/history/history_process.dart';

import 'features/models/model_process_stub.dart'
    if (dart.library.io) 'features/models/model_process.dart';

import 'features/credentials/credential_process_stub.dart'
    if (dart.library.io) 'features/credentials/credential_process.dart';

void main() {
  runApp(CorvusApp(
    engine: configuredLocalEngine(),
    cloudFactory: configuredCloudEngine(),
    historyRepository: configuredHistoryRepository(),
    modelRepository: configuredModelRepository(),
    credentials: configuredCredentialRepository(),
  ));
}
