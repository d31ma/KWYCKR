// @Setup
// @Settings({"path":"catalog","defaults":{"pageSize":20,"cacheEnabled":false,"title":"Catalog"}})
// @WhenProfile("public")
// @WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})
type CatalogSetup struct {
	// @Min(1)
	// @Max(100)
	pageSize     int64
	cacheEnabled bool
	title        string
}

func (CatalogSetup) Configure(execution *BehaviorExecution) (*BehaviorConfiguration, error) {
	return NewBehaviorConfiguration(), nil
}
