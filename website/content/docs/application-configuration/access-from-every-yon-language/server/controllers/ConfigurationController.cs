using Models;

[RequestRoute("/configuration")]
[Public]
class ConfigurationController {
    [GetRoute]
    public Configuration GetConfiguration() {
        var members = BehaviorJSON.Parse(System.Environment.GetEnvironmentVariable("APPLICATION_JSON")!);
        var application = BehaviorJSON.Object(new System.Collections.Generic.Dictionary<string, BehaviorJSON> { ["yon"] = members });
        var settings = Behaviors.properties(typeof(CatalogSettings), application);
        var endpoint = Behaviors.values(typeof(Endpoint), application);
        var pageSize = settings.Get("pageSize").Integer;
        var port = endpoint.Get("port").Integer;
        return new Configuration((int) pageSize, (int) port);
    }
}
