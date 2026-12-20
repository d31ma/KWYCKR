enum class LoginItemStatus(val wire: String) {
    ENABLED("enabled"), DISABLED("disabled"), REQUIRES_APPROVAL("requiresApproval"), DENIED("denied"),
    UNSUPPORTED("unsupported"), UNAVAILABLE("unavailable"), DISPOSED("disposed")
}
