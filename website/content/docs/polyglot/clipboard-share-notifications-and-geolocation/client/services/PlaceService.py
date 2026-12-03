from collections.abc import Callable
from typing import Annotated

@service
class PlaceService:
    geolocation: Annotated[Geolocation, needs]
    clipboard: Annotated[Clipboard, needs]
    place: str = ''
    problem: str = ''

    def locate(self) -> None:
        self._keep_problem(self.geolocation.current_position)

    def copy(self) -> None:
        self._keep_problem(lambda: self.clipboard.write_text(self.place))

    @on_event
    def found(self, found: PositionFound) -> None:
        self.place = f'{found.latitude}, {found.longitude}'

    @on_event
    def failed(self, failed: BrowserCallFailed) -> None:
        self.problem = failed.message

    def _keep_problem(self, call: Callable[[], None]) -> None:
        try:
            call()
        except RuntimeError as refusal:
            self.problem = str(refusal)
