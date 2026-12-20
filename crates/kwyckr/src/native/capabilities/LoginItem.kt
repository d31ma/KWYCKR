class LoginItem internal constructor(private val owner: NativeCapabilityOwner) {
    fun status(): LoginItemStatus = answer("status")
    fun register(): LoginItemStatus = answer("register")
    fun unregister(): LoginItemStatus = answer("unregister")

    private fun answer(operation: String): LoginItemStatus =
        try { named((tacParseJson(owner.answer("loginItem.$operation", emptyMap())) as? Map<*, *>)?.get("status")) }
        catch (_: Exception) { LoginItemStatus.UNAVAILABLE }

    private fun named(status: Any?): LoginItemStatus =
        if (status == null) LoginItemStatus.UNSUPPORTED
        else LoginItemStatus.entries.firstOrNull { it.wire == status } ?: LoginItemStatus.UNAVAILABLE
}
