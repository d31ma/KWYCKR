[Service]
public sealed class OrderService
{
    [Needs]
    private readonly OrderClient _orderClient;

    public int Status = 0;
    public string Title = "";
    public int Mistakes = 0;

    public async System.Threading.Tasks.Task send()
    {
        var failure = await Failure();
        Show(failure.Status, ProblemOf(failure));
    }

    private async System.Threading.Tasks.Task<BehaviorError> Failure()
    {
        try
        {
            await _orderClient.send(BehaviorJSON.Parse("{\"name\":\"\",\"level\":12}"));
            return new BehaviorError("none");
        }
        catch (BehaviorError error)
        {
            return error;
        }
    }

    private static Models.Problem ProblemOf(BehaviorError failure)
    {
        failure.TryReadBody(out Models.Problem problem);
        return problem ?? new Models.Problem("", 0, System.Array.Empty<Models.ProblemEntry>());
    }

    private void Show(int status, Models.Problem problem)
    {
        Status = status;
        Title = problem.Title;
        Mistakes = problem.Errors.Length;
    }
}
