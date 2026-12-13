@Setup
@Settings({"path":"catalog"})
@WhenProfile("public")
@WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})
class CatalogSetup {
    @Min(1)
    @Max(100)
    var pageSize: Int = 20
    var cacheEnabled: Boolean = false
    var title: String = "Catalog"
    companion object {
        fun configure(execution: Behaviors.Execution): Behaviors.Configuration = Behaviors.Configuration()
    }
}
