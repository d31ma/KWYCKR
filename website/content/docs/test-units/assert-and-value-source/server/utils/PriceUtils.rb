class PriceUtils
  def self.with_tax(cents)
    _taxed_price(cents)
  end

  def self._taxed_price(cents)
    raise ArgumentError, "A price is never negative." if cents.negative?

    (cents * 1.2).round
  end
end
