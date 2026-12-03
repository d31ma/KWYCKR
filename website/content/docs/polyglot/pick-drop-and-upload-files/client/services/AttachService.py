from collections.abc import Callable
from typing import Annotated


@service
class AttachService:
    files: Annotated[Files, needs]
    _selected: str = ''
    name: str = ''
    digest: str = ''
    status: str = ''
    problem: str = ''

    def choose(self) -> None:
        self.files.pick('.pdf,image/*', False)

    def upload(self) -> None:
        self._keep_problem(lambda: self.files.upload(self._selected, 'PUT', 'https://uploads.example.com/inbox', 'content-type: application/octet-stream'))

    @on_event
    def picked(self, picked: FilePicked) -> None:
        self.name = f'{picked.name}, {picked.size} bytes'
        self.digest = picked.sha256
        self._selected = picked.id

    @on_event
    def finished(self, finished: UploadFinished) -> None:
        self.status = f'HTTP {finished.status} {finished.error}'

    def _keep_problem(self, call: Callable[[], None]) -> None:
        try:
            call()
        except RuntimeError as refusal:
            self.problem = str(refusal)
