import 'package:task_scheduler_app/data/api/api_client.dart';
import 'package:task_scheduler_app/data/repositories/job_repository_impl.dart';
import 'package:task_scheduler_app/data/repositories/worker_repository_impl.dart';
import 'package:task_scheduler_app/domain/models/job.dart';
import 'package:task_scheduler_app/domain/models/worker.dart';
import 'package:task_scheduler_app/domain/repositories/job_repository_interface.dart';
import 'package:task_scheduler_app/domain/repositories/worker_repository_interface.dart';
import 'package:task_scheduler_app/data/dto/create_job_request.dart';

class SchedulerService {
  final JobRepositoryInterface jobRepository;
  final WorkerRepositoryInterface workerRepository;
  final ApiClient apiClient;

  SchedulerService({
    required this.jobRepository,
    required this.workerRepository,
    required this.apiClient,
  });

  factory SchedulerService.create(ApiClient client) {
    return SchedulerService(
      apiClient: client,
      jobRepository: JobRepositoryImpl(client),
      workerRepository: WorkerRepositoryImpl(client),
    );
  }

  Future<List<Job>> listJobs({int limit = 100, int offset = 0}) =>
      jobRepository.listJobs(limit: limit, offset: offset);

  Future<Job> getJob(String id) => jobRepository.getJob(id);

  Future<Job> createJob(CreateJobRequest request) =>
      jobRepository.createJob(request);

  Future<Job> cancelJob(String id) => jobRepository.cancelJob(id);

  Future<Map<String, dynamic>> getMetrics() => jobRepository.getMetrics();

  Future<List<Job>> listDeadLetterJobs() => jobRepository.listDeadLetterJobs();

  Future<Job> replayDeadLetterJob(String id) =>
      jobRepository.replayDeadLetterJob(id);

  Future<List<Worker>> listWorkers() => workerRepository.listWorkers();

  void updateBaseUrl(String url) => apiClient.updateBaseUrl(url);
}
