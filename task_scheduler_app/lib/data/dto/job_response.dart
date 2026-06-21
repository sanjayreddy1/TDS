import 'package:task_scheduler_app/domain/models/job.dart';

class JobListResponse {
  final List<Job> jobs;
  final int total;

  JobListResponse({required this.jobs, required this.total});

  factory JobListResponse.fromJson(Map<String, dynamic> json) {
    return JobListResponse(
      jobs: (json['jobs'] as List<dynamic>)
          .map((j) => Job.fromJson(j as Map<String, dynamic>))
          .toList(),
      total: (json['total'] as num).toInt(),
    );
  }
}
