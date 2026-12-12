#pragma once

class [[Setup, WhenProfile("public"), WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})]] CatalogSetup {
public:
    static BehaviorAdapters configure(const BehaviorExecution& execution) {
        return BehaviorAdapters();
    }
};
