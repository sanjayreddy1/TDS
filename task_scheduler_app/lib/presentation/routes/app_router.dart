import 'package:flutter/material.dart';
import 'package:task_scheduler_app/presentation/screens/dashboard_screen.dart';
import 'package:task_scheduler_app/presentation/screens/jobs_screen.dart';
import 'package:task_scheduler_app/presentation/screens/job_detail_screen.dart';
import 'package:task_scheduler_app/presentation/screens/create_job_screen.dart';
import 'package:task_scheduler_app/presentation/screens/workers_screen.dart';
import 'package:task_scheduler_app/presentation/screens/settings_screen.dart';

class AppRouter {
  static const String dashboard = '/';
  static const String jobs = '/jobs';
  static const String jobDetail = '/jobs/detail';
  static const String createJob = '/jobs/create';
  static const String workers = '/workers';
  static const String settings = '/settings';

  static Route<dynamic> generateRoute(RouteSettings routeSettings) {
    switch (routeSettings.name) {
      case dashboard:
        return MaterialPageRoute(
          builder: (_) => const DashboardScreen(),
        );
      case jobs:
        return MaterialPageRoute(
          builder: (_) => const JobsScreen(),
        );
      case jobDetail:
        final jobId = routeSettings.arguments as String;
        return MaterialPageRoute(
          builder: (_) => JobDetailScreen(jobId: jobId),
        );
      case createJob:
        return MaterialPageRoute(
          builder: (_) => const CreateJobScreen(),
        );
      case workers:
        return MaterialPageRoute(
          builder: (_) => const WorkersScreen(),
        );
      case settings:
        return MaterialPageRoute(
          builder: (_) => const SettingsScreen(),
        );
      default:
        return MaterialPageRoute(
          builder: (_) => const DashboardScreen(),
        );
    }
  }
}
