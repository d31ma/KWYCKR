
sealed class Handler {
    public static HttpResponseMessage GET(HttpRequestMessage request)
    {
        var response = new HttpResponseMessage(System.Net.HttpStatusCode.NoContent);
        response.Headers.Add("x-phase", "seen-" + request.Method.Method);
        return response;
    }

    public static HttpResponseMessage POST(HttpRequestMessage request)
    {
        var response = new HttpResponseMessage(System.Net.HttpStatusCode.NoContent);
        response.Headers.Add("x-phase", "seen-" + request.Method.Method);
        return response;
    }
}
