import 'package:flutter_test/flutter_test.dart';
import 'package:kivixa/services/math/math_service.dart';

void main() {
  group('MathService Native Bindings Test', () {
    test('Initialization works without throwing', () async {
      expect(() => MathService.instance, returnsNormally);
    });

    test(
      'contingency-table independence test reaches the Rust backend',
      () async {
        final service = MathService.instance;
        await service.initialize();

        final result = await service.chiSquaredIndependenceTest([
          [10, 20],
          [20, 10],
        ], 0.05);

        expect(result.success, isTrue);
        expect(result.testStatistic, closeTo(6.6666666667, 1e-9));
        expect(result.rejectNull, isTrue);
      },
    );
  });
}
