internal static class TacRequestPath
{
    private const string KeptMarks = "-._~!$&'()*+,;=:@/%";
    private const string RefusedMarks = "\\?#";
    private const string RefusedDecodedMarks = "\\/";
    private const char Escape = '%';
    private const int EscapeLength = 2;
    private const int PathLimit = 2048;
    private static readonly string[] Moves = { ".", ".." };
    private static readonly Encoding Strict = new UTF8Encoding(false, true);

    internal static string Written(string path)
    {
        var rooted = path != null && path.StartsWith('/') && !path.StartsWith("//", StringComparison.Ordinal);
        if (!rooted || Holds(path, RefusedMarks)) return null;
        try { return Encoded(path); }
        catch (ArgumentException) { return null; }
    }

    private static string Encoded(string path)
    {
        var bytes = Strict.GetBytes(path);
        var safe = bytes.Length <= PathLimit && path.Split('/').All(SafePart);
        return safe ? string.Concat(bytes.Select(WrittenByte)) : null;
    }

    private static bool Holds(string text, string refused) =>
        text.Any(character => (char.IsAscii(character) && char.IsControl(character)) || refused.Contains(character));

    private static bool SafePart(string part)
    {
        var text = Decoded(part);
        return text != null && !Moves.Contains(text) && !Holds(text, RefusedDecodedMarks);
    }

    private static string Decoded(string part)
    {
        var pieces = part.Split(Escape);
        if (!pieces.Skip(1).All(StartsWithEscape)) return null;
        var bytes = new List<byte>(Strict.GetBytes(pieces[0]));
        foreach (var piece in pieces.Skip(1))
        {
            bytes.Add(byte.Parse(piece[..EscapeLength], NumberStyles.AllowHexSpecifier, CultureInfo.InvariantCulture));
            bytes.AddRange(Strict.GetBytes(piece[EscapeLength..]));
        }
        return Strict.GetString(bytes.ToArray());
    }

    private static bool StartsWithEscape(string piece) =>
        piece.Length >= EscapeLength && piece.Take(EscapeLength).All(char.IsAsciiHexDigit);

    private static string WrittenByte(byte value)
    {
        var character = (char)value;
        var kept = char.IsAsciiLetterOrDigit(character) || KeptMarks.Contains(character);
        return kept ? character.ToString() : Escape + value.ToString("X2", CultureInfo.InvariantCulture);
    }
}
