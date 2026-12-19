#pragma once

class [[Setup]] ProductsSetup {
public:
    static BehaviorAdapters configure(const BehaviorExecution&) {
        BehaviorAdapters adapters;
        adapters.http["products"] = [](const yckr::http::HttpRequestMessage&) {
            yckr::json::JsonArray items;
            items.add("anvil");
            items.add("hammer");
            yckr::json::JsonObject answer;
            answer["items"] = items;
            return yckr::json::JsonNode(answer);
        };
        return adapters;
    }
};
