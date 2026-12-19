#pragma once
#include <string>
#include "../models/Order.hpp"

class [[TestSetup]] OrdersTestSetup {
public:
    static BehaviorAdapters configure(const BehaviorExecution&) {
        BehaviorAdapters adapters;
        adapters.http["orders"] = [](const yckr::http::HttpRequestMessage& request) {
            if (request.requestUri == "/api/claims/a-7") {
                yckr::json::JsonObject conflict;
                conflict["reason"] = "taken";
                conflict["holder"] = "south";
                throw yckr::http::HttpRequestException("HTTP_STATUS", "private fake text", 409, yckr::json::JsonNode(conflict));
            }
            std::string header;
            for (const auto& [name, value] : request.headers.all()) {
                header = value;
            }
            yckr::json::JsonObject answer;
            answer["method"] = request.method.toString();
            answer["path"] = request.requestUri;
            answer["header"] = header;
            answer["item"] = request.content.has_value() ? request.content->readFromJson<Order>().item : std::string("none");
            return yckr::json::JsonNode(answer);
        };
        return adapters;
    }
};
