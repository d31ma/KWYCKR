@Setup
@Settings({"path":"catalog"})
@WhenProfile('public')
@WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})
export default class CatalogSetup {
  @Min(1)
  @Max(100)
  pageSize: integer = 20;
  cacheEnabled: boolean = false;
  title: string = 'Catalog';
  static configure() { return {}; }
}
