@Setup
@Settings({"path":"catalog"})
@WhenProfile('public')
@WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})
export default class CatalogSetup {
  @Min(1)
  @Max(100)
  pageSize = 20;
  cacheEnabled = false;
  title = 'Catalog';
  /** @returns {object} */
  static configure() { return {}; }
}
