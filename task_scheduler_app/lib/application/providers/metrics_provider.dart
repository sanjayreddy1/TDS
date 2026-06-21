import 'dart:async';
import 'package:flutter/foundation.dart';
import 'package:task_scheduler_app/application/services/scheduler_service.dart';
import 'package:task_scheduler_app/core/constants.dart';

class MetricsProvider extends ChangeNotifier {
  final SchedulerService _service;

  int workersOnline = 0;
  int workersTotal = 0;
  int jobsPending = 0;
  int jobsRunning = 0;
  int jobsCompleted = 0;
  int jobsFailed = 0;
  int queueSize = 0;
  String version = '';
  bool _isLoading = false;
  String? _error;
  Timer? _refreshTimer;

  MetricsProvider(this._service);

  bool get isLoading => _isLoading;
  String? get error => _error;

  Future<void> loadMetrics() async {
    _isLoading = true;
    notifyListeners();

    try {
      final data = await _service.getMetrics();
      workersOnline = (data['workers_online'] as num?)?.toInt() ?? 0;
      workersTotal = (data['workers_total'] as num?)?.toInt() ?? 0;
      jobsPending = (data['jobs_pending'] as num?)?.toInt() ?? 0;
      jobsRunning = (data['jobs_running'] as num?)?.toInt() ?? 0;
      jobsCompleted = (data['jobs_completed'] as num?)?.toInt() ?? 0;
      jobsFailed = (data['jobs_failed'] as num?)?.toInt() ?? 0;
      queueSize = (data['queue_size'] as num?)?.toInt() ?? 0;
      version = data['version'] as String? ?? '';
      _error = null;
    } catch (e) {
      _error = e.toString();
    }

    _isLoading = false;
    notifyListeners();
  }

  void startAutoRefresh() {
    _refreshTimer?.cancel();
    _refreshTimer = Timer.periodic(AppConstants.refreshInterval, (_) {
      loadMetrics();
    });
  }

  void stopAutoRefresh() {
    _refreshTimer?.cancel();
    _refreshTimer = null;
  }

  @override
  void dispose() {
    stopAutoRefresh();
    super.dispose();
  }
}
