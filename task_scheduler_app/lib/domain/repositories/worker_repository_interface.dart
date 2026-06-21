import 'package:task_scheduler_app/domain/models/worker.dart';
import 'package:task_scheduler_app/data/dto/worker_status_response.dart';

abstract class WorkerRepositoryInterface {
  Future<List<Worker>> listWorkers();
  Future<WorkerStatusResponse> registerWorker(
      String name, List<String> tags);
}
