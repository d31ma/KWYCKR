#pragma once
#include <string>

struct [[Settings({"path":"catalog"})]] CatalogSettings {
    [[Min(1)]] [[Max(100)]] int pageSize = 20;
    bool cacheEnabled = false;
    std::string title = "Catalog";
};
