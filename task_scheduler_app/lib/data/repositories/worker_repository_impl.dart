import 'package:task_scheduler_app/core/exceptions/app_exception.dart';
import 'package:task_scheduler_app/data/api/api_client.dart';
import 'package:task_scheduler_app/data/api/endpoints.dart';
import 'package:task_scheduler_app/data/dto/worker_status_response.dart';
import 'package:task_scheduler_app/domain/models/worker.dart';
import 'package:task_scheduler_app/domain/repositories/worker_repository_interface.dart';

class WorkerRepositoryImpl implements WorkerRepositoryInterface {
  final ApiClient _api;

  WorkerRepositoryImpl(this._api);

  @override
  Future<List<Worker>> listWorkers() async {
    try {
      final response = await _api.get(Endpoints.workers);
      final listResponse = WorkerListResponse.fromJson(response);
      return listResponse.workers;
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to list workers: $e');
    }
  }

  @override
  Future<WorkerStatusResponse> registerWorker(
      String name, List<String> tags) async {
    try {
      final response = await _api.post(Endpoints.workers, body: {
        'name': name,
        'tags': tags,
      });
      return WorkerStatusResponse(
        id: response['id'] as String,
        name: response['name'] as String,
        status: response['status'] as String,
        currentJob: response['current_job'] as String?,
        tags: (response['tags'] as List<dynamic>?)?.cast<String>() ?? [],
        lastHeartbeat: response['last_heartbeat'] as String? ?? '',
        registeredAt: response['registered_at'] as String? ?? '',
      );
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to register worker: $e');
    }
  }
}

class WorkerStatusResponse {
  final String id;
  final String name;
  final String status;
  final String? currentJob;
  final List<String> tags;
  final String lastHeartbeat;
  final String registeredAt;

  WorkerStatusResponse({
    required this.id,
    required this.name,
    required this.status,
    this.currentJob,
    this.tags = const [],
    this.lastHeartbeat = '',
    this.registeredAt = '',
  });
}
