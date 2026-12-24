import (
	"errors"
	"math"
)

type PriceUtils struct{}

func (prices PriceUtils) WithTax(cents int64) (int64, error) {
	return prices.taxedPrice(cents)
}

func (PriceUtils) taxedPrice(cents int64) (int64, error) {
	if cents < 0 {
		return 0, errors.New("A price is never negative.")
	}
	return int64(math.Round(float64(cents) * 1.2)), nil
}
