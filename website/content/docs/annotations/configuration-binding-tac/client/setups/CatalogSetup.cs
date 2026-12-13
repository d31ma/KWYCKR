[Setup]
[Settings({"path":"catalog"})]
[WhenProfile("public")]
[WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})]
public sealed class CatalogSetup {
    [Min(1)]
    [Max(100)]
    public int pageSize = 20;
    public bool cacheEnabled = false;
    public string title = "Catalog";
    public static BehaviorAdapters configure(BehaviorExecution execution) { return new BehaviorAdapters(); }
}
