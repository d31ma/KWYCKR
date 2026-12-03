open System.Threading.Tasks
open Models

[<Service>]
type OrderService() =
    [<Needs>]
    member val OrderClient : OrderClient = Unchecked.defaultof<OrderClient> with get, set

    member val Status : int = 0 with get, set
    member val Title : string = "" with get, set
    member val Mistakes : int = 0 with get, set

    member this.Send() : Task =
        task {
            let! failure = this.Failure(BehaviorJSON.Parse("{\"name\":\"\",\"level\":12}"))
            this.Show(failure.Status, this.ProblemOf(failure))
        }

    member private this.Failure(order: BehaviorJSON) : Task<BehaviorError> =
        task {
            try
                let! _ = this.OrderClient.send(order)
                return BehaviorError("none")
            with :? BehaviorError as error ->
                return error
        }

    member private this.ProblemOf(failure: BehaviorError) : Problem =
        TacMappingModels.errorBodyProblem failure
        |> Option.defaultValue { Title = ""; Status = 0; Errors = [] }

    member private this.Show(status: int, problem: Problem) : unit =
        this.Status <- status
        this.Title <- problem.Title
        this.Mistakes <- problem.Errors.Length
