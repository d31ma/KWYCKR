import 'dart:convert';
import 'dart:io';

import 'models/Configuration.dart';

@RequestRoute("/configuration")
@Public
class ConfigurationController {
  @GetRoute
  Configuration getConfiguration() {
    final applicationJson = Platform.environment['APPLICATION_JSON']!;
    final application = <String, Object?>{'yon': jsonDecode(applicationJson)};
    final settings = Behaviors.properties(CatalogSettings, application) as Map;
    final endpoint = Behaviors.values(Endpoint, application) as Map;
    return Configuration(settings['pageSize'] as int, endpoint['port'] as int);
  }
}
