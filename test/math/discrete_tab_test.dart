import 'package:flutter_test/flutter_test.dart';
import 'package:kivixa/pages/home/math/discrete_tab.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('MathDiscreteTab Widget Tests', () {
    testWidgets('MathDiscreteTab renders correctly', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        const MaterialApp(home: Scaffold(body: MathDiscreteTab())),
      );
      await tester.pumpAndSettle();

      expect(find.byType(MathDiscreteTab), findsOneWidget);
    });

    testWidgets('MathDiscreteTab has number input', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        const MaterialApp(home: Scaffold(body: MathDiscreteTab())),
      );
      await tester.pumpAndSettle();

      // Should have text fields for number input
      expect(find.byType(TextField), findsWidgets);
    });

    testWidgets('MathDiscreteTab has discrete math sections', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        const MaterialApp(home: Scaffold(body: MathDiscreteTab())),
      );
      await tester.pumpAndSettle();

      // Should have scrollable content
      expect(find.byType(SingleChildScrollView), findsWidgets);
    });

    testWidgets('prime and factor tools share one tab', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        const MaterialApp(home: Scaffold(body: MathDiscreteTab())),
      );
      await tester.pumpAndSettle();

      expect(find.text('Primes & Factors'), findsOneWidget);
      expect(find.byType(Tab), findsNWidgets(3));
      expect(find.text('Combinatorics'), findsNothing);
    });
  });
}
