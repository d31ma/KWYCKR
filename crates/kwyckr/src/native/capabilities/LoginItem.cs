public sealed class LoginItem
{
    private readonly NativeCapabilityOwner owner;
    internal LoginItem(NativeCapabilityOwner owner) { this.owner = owner; }

    public LoginItemStatus Status() => Answer("status");
    public LoginItemStatus Register() => Answer("register");
    public LoginItemStatus Unregister() => Answer("unregister");

    private LoginItemStatus Answer(string operation) => Read(owner.Answer("loginItem." + operation, new()));

    private static LoginItemStatus Read(string text)
    {
        try { return Named(System.Text.Json.Nodes.JsonNode.Parse(text)?["status"]?.GetValue<string>()); }
        catch (Exception) { return LoginItemStatus.Unavailable; }
    }

    private static LoginItemStatus Named(string status) => status switch
    {
        "enabled" => LoginItemStatus.Enabled,
        "disabled" => LoginItemStatus.Disabled,
        "requiresApproval" => LoginItemStatus.RequiresApproval,
        "denied" => LoginItemStatus.Denied,
        "disposed" => LoginItemStatus.Disposed,
        "unsupported" or null => LoginItemStatus.Unsupported,
        _ => LoginItemStatus.Unavailable
    };
}
