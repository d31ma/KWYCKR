use super::MarkerProject;

impl MarkerProject {
    pub(super) const FILES: [(&'static str, &'static str); 14] = [
        (
            "server/application.json",
            r#"{"active":{"profile":"staging"},"catalog":{"page":{"size":7},"cache":{"enabled":true}}}"#,
        ),
        (
            "server/setups/OrdersSetup.fs",
            r"open System
open System.Threading.Tasks

[<Setup>]
type OrdersSetup() =
    static member configure(execution: BehaviorExecution) : BehaviorAdapters =
        let adapters = BehaviorAdapters()
        adapters.authorize <- Func<_, _, _>(fun call current -> Task.FromResult(true))
        adapters
",
        ),
        (
            "server/services/OrdersService.fs",
            r#"open System
open System.Threading.Tasks

[<Service>]
[<Description("Counts the attempts of every order")>]
type OrdersService() =
    let firstWorkingAttempt = 3
    let mutable attempts = 0
    let mutable running = 0
    let mutable most = 0

    member val behaviors : BehaviorContext = Behaviors.create(typeof<OrdersSetup>, "orders", new BehaviorSignal())

    [<Retry({"maxRetries":3,"delayMs":10,"multiplier":2,"maxDelayMs":200,"jitterMs":5})>]
    member this.submit(id: BehaviorJSON) : Task<BehaviorJSON> =
        attempts <- attempts + 1
        this.FailFirstTwoAttempts()
        Task.FromResult(BehaviorJSON.Object(dict [ "id", id; "attempts", BehaviorJSON.From(attempts) ]))

    [<MaxAtOnce({"limit":1,"policy":"reject"})>]
    member this.hold(id: BehaviorJSON) : Task<BehaviorJSON> =
        task {
            do! Task.Delay(500)
            return id
        }

    [<MaxAtOnce({"limit":1,"policy":"block"})>]
    member this.queue(id: BehaviorJSON) : Task<BehaviorJSON> =
        task {
            running <- running + 1
            most <- max most running
            do! Task.Delay(100)
            running <- running - 1
            return BehaviorJSON.From(most)
        }

    member private this.FailFirstTwoAttempts() : unit =
        if attempts < firstWorkingAttempt then
            raise (InvalidOperationException("the payment gateway is unavailable"))
"#,
        ),
        (
            "server/models/OrderReport.fs",
            "type OrderReport =\n    { Submitted: System.Text.Json.Nodes.JsonNode\n      Held: System.Text.Json.Nodes.JsonNode\n      Rejected: string\n      Queued: System.Text.Json.Nodes.JsonNode\n      Description: string }\n",
        ),
        (
            "server/controllers/OrdersController.fs",
            r#"open System.Reflection
open System.Text.Json.Nodes
open System.Threading.Tasks
open Models

[<RequestRoute("/orders")>]
[<Public>]
type OrdersController(orders: OrdersService) =
    [<GetRoute>]
    member this.GetOrders() : OrderReport = this.BuildReport().Result

    member private this.BuildReport() : Task<OrderReport> =
        task {
            let! submitted = orders.submit(BehaviorJSON.From("A-1"))
            let first = orders.hold(BehaviorJSON.From("first"))
            let! rejected =
                task {
                    try
                        let! _ = orders.hold(BehaviorJSON.From("second"))
                        return "accepted"
                    with :? BehaviorError as error ->
                        return error.Code
                }
            let! held = first
            let! queued = Task.WhenAll([| orders.queue(BehaviorJSON.From("left")); orders.queue(BehaviorJSON.From("right")) |])
            let node (value: BehaviorJSON) = JsonNode.Parse(value.ToString())
            return
                { Submitted = node submitted
                  Held = node held
                  Rejected = rejected
                  Queued = node (BehaviorJSON.Array(queued))
                  Description = this.Described() }
        }

    member private this.Described() : string =
        let read = typeof<Behaviors>.GetMethod("TypePolicies", BindingFlags.NonPublic ||| BindingFlags.Static)
        let policies = read.Invoke(null, [| box typeof<OrdersService> |]) :?> BehaviorJSON
        policies.Get("description").Text
"#,
        ),
        (
            "server/setups/CatalogSetup.fs",
            r#"[<Setup>]
[<Settings({"path":"catalog"})>]
[<WhenProfile("development")>]
[<WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})>]
type CatalogSetup() =
    [<Min(1)>]
    [<Max(100)>]
    member val pageSize : int = 20 with get, set

    member val cacheEnabled : bool = false with get, set

    static member configure(execution: BehaviorExecution) : BehaviorAdapters = BehaviorAdapters()
"#,
        ),
        (
            "server/models/Endpoint.fs",
            "type Endpoint() =\n    [<Setting(\"${yon.active.profile:development}\")>]\n    member val profile : string = \"\" with get, set\n",
        ),
        (
            "server/models/Settings.fs",
            "type Settings =\n    { Profile: string\n      PageSize: int\n      CacheEnabled: bool\n      Development: string\n      Active: string\n      CacheOff: string }\n",
        ),
        (
            "server/controllers/SettingsController.fs",
            r#"open System
open Models

[<RequestRoute("/settings")>]
[<Public>]
type SettingsController() =
    static let development = "development"

    [<GetRoute>]
    member this.GetSettings() : Settings =
        let members = BehaviorJSON.Parse(Environment.GetEnvironmentVariable("APPLICATION_JSON"))
        let application = BehaviorJSON.Object(dict [ "yon", members ])
        let catalog = Behaviors.properties(typeof<CatalogSetup>, application)
        let endpoint = Behaviors.values(typeof<Endpoint>, application)
        let profile = endpoint.Get("profile").Text
        let cacheOff = BehaviorJSON.Parse("{\"yon\":{\"catalog\":{\"page\":{\"size\":7},\"cache\":{\"enabled\":false}}}}")
        { Profile = profile
          PageSize = int (catalog.Get("pageSize").Integer)
          CacheEnabled = catalog.Get("cacheEnabled").Boolean
          Development = SettingsController.Select(application, development)
          Active = SettingsController.Select(application, profile)
          CacheOff = SettingsController.Select(cacheOff, development) }

    static member private Select(application: BehaviorJSON, profile: string) : string =
        try
            use signal = new BehaviorSignal()
            use context = Behaviors.create(typeof<CatalogSetup>, "public-catalog", signal, application, profiles = [| profile |])
            "selected"
        with :? BehaviorError as error ->
            error.Code
"#,
        ),
        (
            "server/models/Item.fs",
            "type Item = { Name: string; Level: int64 }\n",
        ),
        (
            "server/controllers/ItemsController.fs",
            r#"open Models

[<RequestRoute("/items")>]
[<Public>]
type ItemsController() =
    [<GetRoute("/{id}")>]
    member this.GetItem([<FromPath>] id: int64) : Item =
        { Name = "read"; Level = id }

    [<PostRoute>]
    [<ResponseStatus(201)>]
    member this.PostItem([<FromBody>] item: Item) : Item =
        item

    [<PatchRoute("/{id}")>]
    member this.PatchItem([<FromPath>] id: int64, [<FromBody>] item: Item) : Item =
        { item with Level = id }

    [<DeleteRoute("/{id}")>]
    member this.DeleteItem([<FromPath>] id: int64) : Item =
        { Name = "deleted"; Level = id }
"#,
        ),
        (
            "server/errors/OrderNotFound.fs",
            "type OrderNotFound(message: string) =\n    inherit System.Exception(message)\n",
        ),
        (
            "server/models/Problem.fs",
            "type Problem = { Code: string }\n",
        ),
        (
            "server/controllers/OrdersErrorHandler.fs",
            r#"open Models

[<ErrorHandler>]
type OrdersErrorHandler() =
    [<HandlesError>]
    [<ResponseStatus(404)>]
    member this.Missing(error: OrderNotFound) : Problem =
        { Code = "order-not-found" }
"#,
        ),
    ];

    pub(super) const RECEIPTS: (&'static str, &'static str) = (
        "server/controllers/ReceiptsController.fs",
        r#"open Models

[<RequestRoute("/receipts")>]
[<Public>]
type ReceiptsController() =
    static let privateErrorSentinel = "PRIVATE_ERROR_SENTINEL"

    [<GetRoute>]
    member this.GetReceipt() : Problem =
        raise (OrderNotFound(privateErrorSentinel))

    [<GetRoute("/broken")>]
    member this.GetBroken() : Problem =
        raise (System.InvalidOperationException(privateErrorSentinel))
"#,
    );
}
