
class Handler:
    @staticmethod
    def GET(request):
        return (204, {"x-phase": "seen-" + request.get_method()}, "")

    @staticmethod
    def POST(request):
        return (204, {"x-phase": "seen-" + request.get_method()}, "")
