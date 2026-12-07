import 'package:shelf/shelf.dart';

class Handler {
  Response GET(Request request) =>
      Response(204, headers: {'x-phase': 'seen-${request.method}'});

  Response POST(Request request) =>
      Response(204, headers: {'x-phase': 'seen-${request.method}'});
}
