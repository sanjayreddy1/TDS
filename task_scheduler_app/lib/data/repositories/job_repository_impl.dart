import 'package:task_scheduler_app/core/exceptions/app_exception.dart';
import 'package:task_scheduler_app/data/api/api_client.dart';
import 'package:task_scheduler_app/data/api/endpoints.dart';
import 'package:task_scheduler_app/data/dto/create_job_request.dart';
import 'package:task_scheduler_app/data/dto/job_response.dart';
import 'package:task_scheduler_app/domain/models/job.dart';
import 'package:task_scheduler_app/domain/repositories/job_repository_interface.dart';

class JobRepositoryImpl implements JobRepositoryInterface {
  final ApiClient _api;

  JobRepositoryImpl(this._api);

  @override
  Future<List<Job>> listJobs({int limit = 100, int offset = 0}) async {
    try {
      final response = await _api.get(Endpoints.jobs, queryParams: {
        'limit': limit.toString(),
        'offset': offset.toString(),
      });
      final listResponse = JobListResponse.fromJson(response);
      return listResponse.jobs;
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to list jobs: $e');
    }
  }

  @override
  Future<Job> getJob(String id) async {
    try {
      final response = await _api.get(Endpoints.jobDetail(id));
      return Job.fromJson(response);
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to get job: $e');
    }
  }

  @override
  Future<Job> createJob(CreateJobRequest request) async {
    try {
      final response = await _api.post(Endpoints.jobs, body: request.toJson());
      return Job.fromJson(response);
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to create job: $e');
    }
  }

  @override
  Future<Job> cancelJob(String id) async {
    try {
      final response = await _api.post(Endpoints.cancelJob(id));
      return Job.fromJson(response);
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to cancel job: $e');
    }
  }

  @override
  Future<Map<String, dynamic>> getMetrics() async {
    try {
      return await _api.get(Endpoints.metrics);
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to get metrics: $e');
    }
  }

  @override
  Future<List<Job>> listDeadLetterJobs() async {
    try {
      final response = await _api.get(Endpoints.deadLetter);
      final listResponse = JobListResponse.fromJson(response);
      return listResponse.jobs;
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to list dead letter jobs: $e');
    }
  }

  @override
  Future<Job> replayDeadLetterJob(String id) async {
    try {
      final response = await _api.post(Endpoints.replayDeadLetter(id));
      return Job.fromJson(response);
    } on AppException {
      rethrow;
    } catch (e) {
      throw AppException('Failed to replay dead letter job: $e');
    }
  }
}
