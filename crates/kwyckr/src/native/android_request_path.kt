
private object TacRequestPath {
    private const val KEPT_MARKS = "-._~!\$&'()*+,;=:@/%"
    private const val MOST_BYTES = 2048
    private const val ESCAPE_LENGTH = 2
    private const val HEXADECIMAL = 16
    private val REFUSED = Regex("[\\x00-\\x1f\\x7f\\\\?#]|%(?![0-9A-Fa-f]{2})")
    private val REFUSED_DECODED = Regex("[\\x00-\\x1f\\x7f\\\\/]")
    private val MOVES = setOf(".", "..")

    fun written(path: String): String? {
        val rooted = path.startsWith("/") && !path.startsWith("//")
        if (!rooted || REFUSED.containsMatchIn(path)) return null
        return try { encoded(path) } catch (_: java.nio.charset.CharacterCodingException) { null }
    }

    private fun encoded(path: String): String? {
        val bytes = bytes(path)
        val safe = bytes.size <= MOST_BYTES && path.split('/').all { safePart(it) }
        return if (safe) bytes.joinToString("") { writtenByte(it) } else null
    }

    private fun bytes(text: String): ByteArray {
        val encoded = Charsets.UTF_8.newEncoder().encode(java.nio.CharBuffer.wrap(text))
        return ByteArray(encoded.remaining()).also { encoded.get(it) }
    }

    private fun safePart(part: String): Boolean {
        val text = decoded(part)
        return text !in MOVES && !REFUSED_DECODED.containsMatchIn(text)
    }

    private fun decoded(part: String): String {
        val pieces = part.split('%')
        val written = java.io.ByteArrayOutputStream()
        written.write(bytes(pieces.first()))
        for (piece in pieces.drop(1)) {
            written.write(piece.take(ESCAPE_LENGTH).toInt(HEXADECIMAL))
            written.write(bytes(piece.drop(ESCAPE_LENGTH)))
        }
        return Charsets.UTF_8.newDecoder().decode(java.nio.ByteBuffer.wrap(written.toByteArray())).toString()
    }

    private fun writtenByte(byte: Byte): String {
        val character = (byte.toInt() and 0xff).toChar()
        val kept = character in 'a'..'z' || character in 'A'..'Z' || character in '0'..'9' || character in KEPT_MARKS
        return if (kept) character.toString() else "%%%02X".format(java.util.Locale.ROOT, character.code)
    }
}
