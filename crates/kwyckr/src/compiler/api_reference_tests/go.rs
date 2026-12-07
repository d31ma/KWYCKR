use super::ErrorProject;

impl ErrorProject {
    const GO_ERRORS: [(&'static str, &'static str); 4] = [
        (
            "errors/OrderNotFound",
            "type OrderNotFound struct{}\n\nfunc (failure *OrderNotFound) Error() string { return \"PRIVATE_ERROR_SENTINEL\" }\n",
        ),
        (
            "errors/OrderGone",
            "type OrderGone struct{}\n\nfunc (failure *OrderGone) Error() string { return \"PRIVATE_ERROR_SENTINEL\" }\n\nfunc (failure *OrderGone) Unwrap() error { return &OrderNotFound{} }\n",
        ),
        (
            "errors/OrderBroken",
            "type OrderBroken struct{}\n\nfunc (failure *OrderBroken) Error() string { return \"PRIVATE_ERROR_SENTINEL\" }\n",
        ),
        (
            "models/Problem",
            "type Problem struct {\n\tCode string `json:\"code\"`\n}\n",
        ),
    ];

    const GO_SERVICE: (&'static str, &'static str) = (
        "services/OrdersService",
        r#"import "fmt"

// @Service()
type OrdersService struct{}

func (service *OrdersService) Find() (Problem, error) {
	return Problem{}, fmt.Errorf("PRIVATE_ERROR_SENTINEL: %w", &OrderNotFound{})
}
"#,
    );

    const GO_CONTROLLERS: [(&'static str, &'static str); 2] = [
        (
            "controllers/OrdersController",
            r#"import "fmt"

// @RequestRoute("/orders")
// @Public
// @NeedsAll()
type OrdersController struct {
	orders *OrdersService
}

func (controller *OrdersController) privateMessage() string {
	return "PRIVATE_ERROR_SENTINEL"
}

// @GetRoute
func (controller *OrdersController) GetOrder() (Problem, error) {
	return Problem{}, &OrderNotFound{}
}

// @GetRoute("/gone")
func (controller *OrdersController) GetGone() (Problem, error) {
	return Problem{}, fmt.Errorf("PRIVATE_ERROR_SENTINEL: %w", &OrderGone{})
}

// @GetRoute("/service")
func (controller *OrdersController) GetService() (Problem, error) {
	return controller.orders.Find()
}

// @GetRoute("/unknown")
func (controller *OrdersController) GetUnknown() (Problem, error) {
	return Problem{}, fmt.Errorf("%s", controller.privateMessage())
}

// @GetRoute("/broken")
func (controller *OrdersController) GetBroken() (Problem, error) {
	return Problem{}, &OrderBroken{}
}

// @GetRoute("/plain")
func (controller *OrdersController) GetPlain() Problem {
	return Problem{Code: "plain"}
}

// @GetRoute("/panic")
func (controller *OrdersController) GetPanic() Problem {
	panic(controller.privateMessage())
}
"#,
        ),
        (
            "controllers/StatusController",
            r#"// @RequestRoute("/status")
// @Public
type StatusController struct{}

// @GetRoute
func (controller *StatusController) GetStatus() (Problem, error) {
	return Problem{}, &OrderNotFound{}
}
"#,
        ),
    ];

    const GO_HANDLER: (&'static str, &'static str) = (
        "controllers/OrdersErrorHandler",
        r#"import (
	"fmt"
	"net/http"
)

// @ErrorHandler
type OrdersErrorHandler struct{}

// @HandlesError
// @ResponseStatus(404)
func (handler *OrdersErrorHandler) Missing(failure *OrderNotFound) Problem {
	return Problem{Code: "missing"}
}

// @HandlesError
// @ResponseStatus(410)
func (handler *OrdersErrorHandler) Gone(failure *OrderGone) Problem {
	return Problem{Code: "gone"}
}

// @HandlesError
// @ResponseStatus(503)
func (handler *OrdersErrorHandler) Broken(failure *OrderBroken, request *http.Request) (Problem, error) {
	return Problem{}, fmt.Errorf("PRIVATE_ERROR_SENTINEL")
}
"#,
    );

    const GO_CATCH_ALL_FIRST_HANDLER: (&'static str, &'static str) = (
        "controllers/OrdersErrorHandler",
        r#"// @ErrorHandler
type OrdersErrorHandler struct{}

// @HandlesError
// @ResponseStatus(400)
func (handler *OrdersErrorHandler) Other(failure error) Problem {
	return Problem{Code: "other"}
}

// @HandlesError
// @ResponseStatus(410)
func (handler *OrdersErrorHandler) Gone(failure *OrderGone) Problem {
	return Problem{Code: "gone"}
}

// @HandlesError
// @ResponseStatus(404)
func (handler *OrdersErrorHandler) Missing(failure *OrderNotFound) Problem {
	return Problem{Code: "missing"}
}
"#,
    );

    pub(super) const GO_FILES: [(&'static str, &'static str); 8] = [
        Self::GO_ERRORS[0],
        Self::GO_ERRORS[1],
        Self::GO_ERRORS[2],
        Self::GO_ERRORS[3],
        Self::GO_SERVICE,
        Self::GO_CONTROLLERS[0],
        Self::GO_CONTROLLERS[1],
        Self::GO_HANDLER,
    ];

    pub(super) const GO_CATCH_ALL_FIRST_FILES: [(&'static str, &'static str); 8] = [
        Self::GO_ERRORS[0],
        Self::GO_ERRORS[1],
        Self::GO_ERRORS[2],
        Self::GO_ERRORS[3],
        Self::GO_SERVICE,
        Self::GO_CONTROLLERS[0],
        Self::GO_CONTROLLERS[1],
        Self::GO_CATCH_ALL_FIRST_HANDLER,
    ];
}
