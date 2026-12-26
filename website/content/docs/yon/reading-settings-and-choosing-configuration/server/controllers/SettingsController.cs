using Models;

[RequestRoute("/settings")]
[Public]
class SettingsController {
    [GetRoute]
    public Settings GetSettings() {
        var members = BehaviorJSON.Parse(System.Environment.GetEnvironmentVariable("APPLICATION_JSON")!);
        var application = BehaviorJSON.Object(new System.Collections.Generic.Dictionary<string, BehaviorJSON> { ["yon"] = members });
        var catalog = Behaviors.properties(typeof(CatalogSetup), application);
        var endpoint = Behaviors.values(typeof(Endpoint), application);
        var profile = endpoint.Get("profile").Text;
        using var signal = new BehaviorSignal();
        var profiles = new[] { profile };
        using var context = Behaviors.create(typeof(CatalogSetup), "public-catalog", signal, application, profiles: profiles);
        return new Settings(profile, (int) catalog.Get("pageSize").Integer);
    }
}
