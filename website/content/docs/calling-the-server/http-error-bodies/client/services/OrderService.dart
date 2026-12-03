@Service
class OrderService {
  @Needs
  final OrderClient orderClient;
  int status = 0;
  String title = '';
  int mistakes = 0;

  Future<void> send() async {
    final failure = await _failure();
    _show(BehaviorErrors.status(failure), _problemOf(failure));
  }

  Future<BehaviorError> _failure() async {
    try {
      await orderClient.send({'name': '', 'level': 12});
      return BehaviorError('none');
    } on BehaviorError catch (error) {
      return error;
    }
  }

  Problem _problemOf(BehaviorError failure) =>
      BehaviorErrors.body(failure, tachyonReadModelProblem) ?? const Problem('', 0, []);

  void _show(int status, Problem problem) {
    this.status = status;
    title = problem.title;
    mistakes = problem.errors.length;
  }
}
