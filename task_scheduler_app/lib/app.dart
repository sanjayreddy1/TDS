import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'package:task_scheduler_app/application/providers/job_provider.dart';
import 'package:task_scheduler_app/application/providers/metrics_provider.dart';
import 'package:task_scheduler_app/application/providers/worker_provider.dart';
import 'package:task_scheduler_app/application/services/auth_service.dart';
import 'package:task_scheduler_app/application/services/scheduler_service.dart';
import 'package:task_scheduler_app/core/theme.dart';
import 'package:task_scheduler_app/data/api/api_client.dart';
import 'package:task_scheduler_app/presentation/routes/app_router.dart';

class TaskSchedulerApp extends StatefulWidget {
  const TaskSchedulerApp({super.key});

  @override
  State<TaskSchedulerApp> createState() => _TaskSchedulerAppState();
}

class _TaskSchedulerAppState extends State<TaskSchedulerApp> {
  late final ApiClient _apiClient;
  late final SchedulerService _schedulerService;
  late final AuthService _authService;

  @override
  void initState() {
    super.initState();
    _apiClient = ApiClient();
    _authService = AuthService();
    _schedulerService = SchedulerService.create(_apiClient);
    _initBaseUrl();
  }

  Future<void> _initBaseUrl() async {
    final url = await _authService.getBaseUrl();
    if (url != null && url.isNotEmpty) {
      _apiClient.updateBaseUrl(url);
    }
  }

  @override
  void dispose() {
    _apiClient.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return MultiProvider(
      providers: [
        Provider<SchedulerService>.value(value: _schedulerService),
        Provider<AuthService>.value(value: _authService),
        ChangeNotifierProvider(create: (_) => JobProvider(_schedulerService)),
        ChangeNotifierProvider(
            create: (_) => WorkerProvider(_schedulerService)),
        ChangeNotifierProvider(
            create: (_) => MetricsProvider(_schedulerService)),
      ],
      child: MaterialApp(
        title: 'Task Scheduler',
        theme: AppTheme.darkTheme,
        debugShowCheckedModeBanner: false,
        onGenerateRoute: AppRouter.generateRoute,
      ),
    );
  }
}
