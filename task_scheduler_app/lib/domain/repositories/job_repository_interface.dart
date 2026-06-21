import 'package:task_scheduler_app/domain/models/job.dart';
import 'package:task_scheduler_app/data/dto/create_job_request.dart';

abstract class JobRepositoryInterface {
  Future<List<Job>> listJobs({int limit = 100, int offset = 0});
  Future<Job> getJob(String id);
  Future<Job> createJob(CreateJobRequest request);
  Future<Job> cancelJob(String id);
  Future<Map<String, dynamic>> getMetrics();
  Future<List<Job>> listDeadLetterJobs();
  Future<Job> replayDeadLetterJob(String id);
}
