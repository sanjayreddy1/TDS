import 'package:flutter/foundation.dart';
import 'package:task_scheduler_app/domain/models/worker.dart';
import 'package:task_scheduler_app/application/services/scheduler_service.dart';

class WorkerProvider extends ChangeNotifier {
  final SchedulerService _service;

  List<Worker> _workers = [];
  bool _isLoading = false;
  String? _error;

  WorkerProvider(this._service);

  List<Worker> get workers => _workers;
  bool get isLoading => _isLoading;
  String? get error => _error;

  int get onlineCount =>
      _workers.where((w) => w.status.value == 'online').length;

  int get busyCount =>
      _workers.where((w) => w.status.value == 'busy').length;

  int get offlineCount =>
      _workers.where((w) => w.status.value == 'offline').length;

  Future<void> loadWorkers() async {
    _isLoading = true;
    _error = null;
    notifyListeners();

    try {
      _workers = await _service.listWorkers();
    } catch (e) {
      _error = e.toString();
    }

    _isLoading = false;
    notifyListeners();
  }
}
