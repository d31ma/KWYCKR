import os
import sys

sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "../repositories")))

from python_language_repository import PythonLanguageRepository
from python_byckr_repository import PythonByckrRepository


class PythonLanguageService:
    def __init__(self, repository=None, byckr_repository=None):
        self.repository = repository or PythonLanguageRepository()
        self.byckr_repository = byckr_repository or PythonByckrRepository()

    def describe(self, request):
        request_id = self.repository.request_id(request)
        return {
            "language": "python",
            "message": "Hello from Python!",
            "requestId": request_id,
            "byckr": self.byckr_repository.write_sample("python", request_id),
        }

    def version_details(self, request):
        return {
            "message": "Hello from Yon version service!",
            "version": self.repository.version(request),
            "context": request.get("context", {}),
        }

    def delete_version(self, request):
        return {
            "message": "Hello from Yon version service!",
            "method": "DELETE",
            "version": self.repository.version(request),
            "context": request.get("context", {}),
        }

    def patch_version(self, request):
        paths = request.get("paths", {})
        return {
            "message": "Hello from Yon version service!",
            "method": "PATCH",
            "version": self.repository.version(request),
            "path": paths,
            "body": request.get("body"),
            "context": request.get("context", {}),
        }
