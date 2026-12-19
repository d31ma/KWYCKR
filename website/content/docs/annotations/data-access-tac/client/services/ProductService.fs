[<Service>]
type ProductService() =
    member val summary : string = "Not loaded." with get, set

    member this.load() : unit = this.summary <- "This service does not read the store yet."
