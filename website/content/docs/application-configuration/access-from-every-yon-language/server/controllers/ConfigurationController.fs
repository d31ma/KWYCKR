open System
open Models

[<RequestRoute("/configuration")>]
[<Public>]
type ConfigurationController() =
    [<GetRoute>]
    member this.GetConfiguration() : Configuration =
        let members = BehaviorJSON.Parse(Environment.GetEnvironmentVariable("APPLICATION_JSON"))
        let application = BehaviorJSON.Object(dict [ "yon", members ])
        let settings = Behaviors.properties(typeof<CatalogSettings>, application)
        let endpoint = Behaviors.values(typeof<Endpoint>, application)
        let pageSize = settings.Get("pageSize").Integer
        let port = endpoint.Get("port").Integer
        { PageSize = int pageSize; Port = int port }
