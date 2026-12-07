use super::ErrorProject;

impl ErrorProject {
    pub(super) const PYTHON_FILES: &'static [(&'static str, &'static str)] = &[
        (
            "errors/OrderNotFound",
            "class OrderNotFound(Exception):\n    pass\n",
        ),
        (
            "errors/OrderGone",
            "class OrderGone(OrderNotFound):\n    pass\n",
        ),
        (
            "errors/OrderBroken",
            "class OrderBroken(Exception):\n    pass\n",
        ),
        (
            "errors/OrderInvalid",
            "class OrderInvalid(Exception):\n    pass\n",
        ),
        (
            "models/Problem",
            "from dataclasses import dataclass\n@dataclass\nclass Problem:\n    code: str\n",
        ),
        (
            "services/OrdersService",
            "from models import Problem\n@Service\nclass OrdersService:\n    def find(self) -> Problem:\n        raise OrderNotFound('PRIVATE_ERROR_SENTINEL')\n",
        ),
        (
            "controllers/OrdersController",
            r#"from models import Problem
@RequestRoute("/orders")
@Public
@needs_all()
class OrdersController:
    _PRIVATE_MESSAGE: str = 'PRIVATE_ERROR_SENTINEL'
    orders: OrdersService
    @GetRoute
    def get_order(self) -> Problem:
        raise OrderNotFound(self._PRIVATE_MESSAGE)
    @GetRoute("/gone")
    def get_gone(self) -> Problem:
        raise OrderGone(self._PRIVATE_MESSAGE)
    @GetRoute("/service")
    def get_service(self) -> Problem:
        return self.orders.find()
    @GetRoute("/unknown")
    def get_unknown(self) -> Problem:
        raise ValueError(self._PRIVATE_MESSAGE)
    @GetRoute("/broken")
    def get_broken(self) -> Problem:
        raise OrderBroken(self._PRIVATE_MESSAGE)
    @GetRoute("/invalid")
    def get_invalid(self) -> Problem:
        raise OrderInvalid(self._PRIVATE_MESSAGE)
"#,
        ),
        (
            "controllers/StatusController",
            r#"from models import Problem
@RequestRoute("/status")
@Public
class StatusController:
    @GetRoute
    def get_status(self) -> Problem:
        raise OrderNotFound('PRIVATE_ERROR_SENTINEL')
"#,
        ),
        (
            "controllers/OrdersErrorHandler",
            r"from models import Problem
@ErrorHandler
class OrdersErrorHandler:
    _PRIVATE_MESSAGE: str = 'PRIVATE_ERROR_SENTINEL'
    @HandlesError
    @ResponseStatus(404)
    def missing(self, error: OrderNotFound) -> Problem:
        return Problem('missing')
    @HandlesError
    @ResponseStatus(410)
    def gone(self, error: OrderGone) -> Problem:
        return Problem('gone')
    @HandlesError
    @ResponseStatus(503)
    def broken(self, error: OrderBroken, request) -> Problem:
        raise ValueError(self._PRIVATE_MESSAGE)
    @HandlesError
    @ResponseStatus(422)
    def invalid(self, error: OrderInvalid) -> Problem:
        return {'wrong': self._PRIVATE_MESSAGE}
",
        ),
    ];
}
