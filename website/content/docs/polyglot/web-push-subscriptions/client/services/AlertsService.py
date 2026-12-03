from collections.abc import Callable
from typing import Annotated, ClassVar

@service
class AlertsService:
    _SERVER_KEY: ClassVar[str] = 'BEl62iUYgUivxIkv69yViEuiBIa-Ib9-SkvMeAtA3LFgDzkrxZJjSgSnfckjBJuBkr3qBUYIHBQFLXYp5Nksh8U'
    push: Annotated[Push, needs]
    endpoint: str = ''
    problem: str = ''

    def turn_on(self) -> None:
        self._keep_problem(lambda: self.push.subscribe(self._SERVER_KEY))

    def turn_off(self) -> None:
        self._keep_problem(self.push.unsubscribe)

    @on_event
    def subscribed(self, subscribed: PushSubscribed) -> None:
        self.endpoint = subscribed.endpoint

    @on_event
    def unsubscribed(self, unsubscribed: PushUnsubscribed) -> None:
        self.endpoint = ''

    @on_event
    def failed(self, failed: BrowserCallFailed) -> None:
        self.problem = failed.message

    def _keep_problem(self, call: Callable[[], None]) -> None:
        try:
            call()
        except RuntimeError as refusal:
            self.problem = str(refusal)
