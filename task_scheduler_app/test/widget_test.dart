import 'package:flutter_test/flutter_test.dart';
import 'package:task_scheduler_app/app.dart';

void main() {
  testWidgets('App loads dashboard', (WidgetTester tester) async {
    await tester.pumpWidget(const TaskSchedulerApp());
    expect(find.text('Task Scheduler'), findsOneWidget);
  });
}
