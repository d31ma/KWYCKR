import models.Problem

@Service
class OrderService {
    @Needs
    private val orderClient: OrderClient
    var status: Int = 0
    var title: String = ""
    var mistakes: Int = 0

    suspend fun send() {
        val failure = failure()
        show(failure.status, problemOf(failure))
    }

    private suspend fun failure(): Behaviors.Failure {
        try {
            orderClient.send(mapOf("name" to "", "level" to 12))
            return Behaviors.Failure("none", null, "no failure")
        } catch (error: Behaviors.Failure) {
            return error
        }
    }

    private fun problemOf(failure: Behaviors.Failure): Problem =
        Behaviors.errorBody<Problem>(failure) ?: Problem("", 0, emptyList())

    private fun show(status: Int, problem: Problem) {
        this.status = status
        title = problem.title
        mistakes = problem.errors.size
    }
}
