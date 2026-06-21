import 'package:flutter/foundation.dart';
import 'package:task_scheduler_app/domain/models/job.dart';
import 'package:task_scheduler_app/application/services/scheduler_service.dart';
import 'package:task_scheduler_app/data/dto/create_job_request.dart';

class JobProvider extends ChangeNotifier {
  final SchedulerService _service;

  List<Job> _jobs = [];
  Job? _selectedJob;
  bool _isLoading = false;
  String? _error;
  String? _statusFilter;

  JobProvider(this._service);

  List<Job> get jobs => _jobs;
  Job? get selectedJob => _selectedJob;
  bool get isLoading => _isLoading;
  String? get error => _error;
  String? get statusFilter => _statusFilter;

  List<Job> get filteredJobs {
    if (_statusFilter == null || _statusFilter!.isEmpty) return _jobs;
    return _jobs.where((j) => j.status.value == _statusFilter).toList();
  }

  void setStatusFilter(String? status) {
    _statusFilter = status;
    notifyListeners();
  }

  Future<void> loadJobs() async {
    _isLoading = true;
    _error = null;
    notifyListeners();

    try {
      _jobs = await _service.listJobs();
    } catch (e) {
      _error = e.toString();
    }

    _isLoading = false;
    notifyListeners();
  }

  Future<void> loadJobDetail(String id) async {
    _isLoading = true;
    _error = null;
    notifyListeners();

    try {
      _selectedJob = await _service.getJob(id);
    } catch (e) {
      _error = e.toString();
    }

    _isLoading = false;
    notifyListeners();
  }

  Future<bool> createJob(CreateJobRequest request) async {
    _isLoading = true;
    _error = null;
    notifyListeners();

    try {
      await _service.createJob(request);
      await loadJobs();
      return true;
    } catch (e) {
      _error = e.toString();
      _isLoading = false;
      notifyListeners();
      return false;
    }
  }

  Future<bool> cancelJob(String id) async {
    try {
      await _service.cancelJob(id);
      await loadJobs();
      return true;
    } catch (e) {
      _error = e.toString();
      notifyListeners();
      return false;
    }
  }

  Future<bool> replayDeadLetter(String id) async {
    try {
      await _service.replayDeadLetterJob(id);
      await loadJobs();
      return true;
    } catch (e) {
      _error = e.toString();
      notifyListeners();
      return false;
    }
  }
}
