// @Service
type ProductService struct {
	Summary string
}

// @OnStart
func (product *ProductService) Start() {
	product.Summary = "Not loaded."
}

func (product *ProductService) Load() {
	product.Summary = "This service does not read the store yet."
}
