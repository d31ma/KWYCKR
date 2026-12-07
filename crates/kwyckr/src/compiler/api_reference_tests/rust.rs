use super::ErrorProject;

impl ErrorProject {
    pub(super) const RUST_FILES: [(&'static str, &'static str); 8] = [
        (
            "errors/OrderNotFound",
            r#"#[derive(Debug)]
pub struct OrderNotFound;

impl std::fmt::Display for OrderNotFound {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("PRIVATE_ERROR_SENTINEL")
    }
}

impl std::error::Error for OrderNotFound {}
"#,
        ),
        (
            "errors/OrderGone",
            r#"#[derive(Debug)]
pub struct OrderGone;

impl std::fmt::Display for OrderGone {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("PRIVATE_ERROR_SENTINEL")
    }
}

impl std::error::Error for OrderGone {}
"#,
        ),
        (
            "errors/OrderBroken",
            r#"#[derive(Debug)]
pub struct OrderBroken;

impl std::fmt::Display for OrderBroken {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("PRIVATE_ERROR_SENTINEL")
    }
}

impl std::error::Error for OrderBroken {}
"#,
        ),
        (
            "models/Problem",
            "pub struct Problem {\n    pub code: String,\n}\n",
        ),
        (
            "services/OrdersService",
            r"use crate::models::Problem;

#[Service()]
struct OrdersService {}

impl OrdersService {
    fn new() -> Self {
        Self {}
    }

    fn find(&self) -> Result<Problem, OrderNotFound> {
        Err(OrderNotFound)
    }
}
",
        ),
        (
            "controllers/OrdersController",
            r#"use crate::models::Problem;

#[RequestRoute("/orders")]
#[Public]
#[NeedsAll()]
struct OrdersController {
    orders: std::sync::Arc<OrdersService>,
}

impl OrdersController {
    const PRIVATE_MESSAGE: &str = "PRIVATE_ERROR_SENTINEL";

    #[GetRoute]
    fn get_order(&self) -> Result<Problem, OrderNotFound> {
        Err(OrderNotFound)
    }

    #[GetRoute("/gone")]
    fn get_gone(&self) -> Result<Problem, Box<dyn std::error::Error>> {
        Err(Box::new(OrderGone))
    }

    #[GetRoute("/service")]
    fn get_service(&self) -> Result<Problem, OrderNotFound> {
        let problem = self.orders.find()?;
        Ok(problem)
    }

    #[GetRoute("/unknown")]
    fn get_unknown(&self) -> Result<Problem, std::io::Error> {
        Err(std::io::Error::other(Self::PRIVATE_MESSAGE))
    }

    #[GetRoute("/broken")]
    fn get_broken(&self) -> Result<Problem, OrderBroken> {
        Err(OrderBroken)
    }

    #[GetRoute("/plain")]
    fn get_plain(&self) -> Problem {
        Problem { code: String::from("plain") }
    }

    #[GetRoute("/panic")]
    fn get_panic(&self) -> Problem {
        panic!("{}", Self::PRIVATE_MESSAGE)
    }
}
"#,
        ),
        (
            "controllers/StatusController",
            r#"use crate::models::Problem;

#[RequestRoute("/status")]
#[Public]
struct StatusController {}

impl StatusController {
    fn new() -> Self {
        Self {}
    }

    #[GetRoute]
    fn get_status(&self) -> Result<Problem, Box<dyn std::error::Error>> {
        Err(Box::new(OrderNotFound))
    }
}
"#,
        ),
        (
            "controllers/OrdersErrorHandler",
            r#"use crate::models::Problem;

#[ErrorHandler]
struct OrdersErrorHandler {}

impl OrdersErrorHandler {
    fn new() -> Self {
        Self {}
    }

    #[HandlesError]
    #[ResponseStatus(404)]
    fn missing(&self, error: &OrderNotFound) -> Problem {
        Problem { code: String::from("missing") }
    }

    #[HandlesError]
    #[ResponseStatus(410)]
    fn gone(&self, error: &OrderGone) -> Result<Problem, std::io::Error> {
        Ok(Problem { code: String::from("gone") })
    }

    #[HandlesError]
    #[ResponseStatus(503)]
    fn broken(&self, error: &OrderBroken, request: &http::Request<Vec<u8>>) -> Result<Problem, std::io::Error> {
        Err(std::io::Error::other("PRIVATE_ERROR_SENTINEL"))
    }
}
"#,
        ),
    ];
}
