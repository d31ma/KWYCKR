use super::ErrorProject;

impl ErrorProject {
    pub(super) const JAVASCRIPT_FILES: &'static [(&'static str, &'static str)] = &[
        (
            "errors/OrderNotFound",
            "class OrderNotFound extends Error {}\n",
        ),
        (
            "errors/OrderGone",
            "class OrderGone extends OrderNotFound {}\n",
        ),
        ("errors/OrderBroken", "class OrderBroken extends Error {}\n"),
        (
            "errors/OrderInvalid",
            "class OrderInvalid extends Error {}\n",
        ),
        (
            "models/Problem",
            "/**\n * @typedef {Object} Problem\n * @property {string} code\n */\nexport {}\n",
        ),
        (
            "services/OrdersService",
            r"@Service
class OrdersService {
  find() { throw new OrderNotFound('PRIVATE_ERROR_SENTINEL'); }
}
",
        ),
        (
            "controllers/OrdersController",
            r#"@RequestRoute("/orders")
@Public
@NeedsAll()
class OrdersController {
  /** @type {string} */
  static _PRIVATE_MESSAGE = 'PRIVATE_ERROR_SENTINEL';
  ordersService;
  /** @returns {Problem} */
  @GetRoute
  getOrder() { throw new OrderNotFound(OrdersController._PRIVATE_MESSAGE); }
  /** @returns {Problem} */
  @GetRoute("/gone")
  getGone() { throw new OrderGone(OrdersController._PRIVATE_MESSAGE); }
  /** @returns {Problem} */
  @GetRoute("/service")
  getService() { return this.ordersService.find(); }
  /** @returns {Problem} */
  @GetRoute("/unknown")
  getUnknown() { throw new TypeError(OrdersController._PRIVATE_MESSAGE); }
  /** @returns {Problem} */
  @GetRoute("/broken")
  getBroken() { throw new OrderBroken(OrdersController._PRIVATE_MESSAGE); }
  /** @returns {Problem} */
  @GetRoute("/invalid")
  getInvalid() { throw new OrderInvalid(OrdersController._PRIVATE_MESSAGE); }
}
"#,
        ),
        (
            "controllers/StatusController",
            r#"@RequestRoute("/status")
@Public
class StatusController {
  /** @returns {Problem} */
  @GetRoute
  getStatus() { throw new OrderNotFound('PRIVATE_ERROR_SENTINEL'); }
}
"#,
        ),
        (
            "controllers/OrdersErrorHandler",
            r"@ErrorHandler
class OrdersErrorHandler {
  /** @type {string} */
  static _PRIVATE_MESSAGE = 'PRIVATE_ERROR_SENTINEL';
  /**
   * @param {OrderNotFound} error
   * @returns {Problem}
   */
  @HandlesError
  @ResponseStatus(404)
  missing(error) { return { code: 'missing' }; }
  /**
   * @param {OrderGone} error
   * @returns {Problem}
   */
  @HandlesError
  @ResponseStatus(410)
  gone(error) { return { code: 'gone' }; }
  /**
   * @param {OrderBroken} error
   * @param {Request} request
   * @returns {Problem}
   */
  @HandlesError
  @ResponseStatus(503)
  broken(error, request) { throw new TypeError(OrdersErrorHandler._PRIVATE_MESSAGE); }
  /**
   * @param {OrderInvalid} error
   * @returns {Problem}
   */
  @HandlesError
  @ResponseStatus(422)
  invalid(error) { return { wrong: OrdersErrorHandler._PRIVATE_MESSAGE }; }
}
",
        ),
    ];
}
