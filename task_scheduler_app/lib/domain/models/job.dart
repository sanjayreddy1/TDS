import 'package:task_scheduler_app/domain/enums/job_status.dart';
import 'package:task_scheduler_app/domain/enums/priority.dart';

class Job {
  final String id;
  final String jobType;
  final Map<String, dynamic> payload;
  final JobStatus status;
  final Priority priority;
  final int maxRetries;
  final int retryCount;
  final int retryDelaySeconds;
  final DateTime? scheduledAt;
  final DateTime? startedAt;
  final DateTime? completedAt;
  final String? assignedWorker;
  final Map<String, dynamic>? result;
  final String? errorMessage;
  final DateTime createdAt;
  final DateTime updatedAt;

  Job({
    required this.id,
    required this.jobType,
    required this.payload,
    required this.status,
    required this.priority,
    this.maxRetries = 3,
    this.retryCount = 0,
    this.retryDelaySeconds = 10,
    this.scheduledAt,
    this.startedAt,
    this.completedAt,
    this.assignedWorker,
    this.result,
    this.errorMessage,
    required this.createdAt,
    required this.updatedAt,
  });

  factory Job.fromJson(Map<String, dynamic> json) {
    return Job(
      id: json['id'] as String,
      jobType: json['job_type'] as String,
      payload: Map<String, dynamic>.from(json['payload'] as Map),
      status: JobStatus.fromString(json['status'] as String),
      priority: Priority.fromString(json['priority'] as String),
      maxRetries: (json['max_retries'] as num?)?.toInt() ?? 3,
      retryCount: (json['retry_count'] as num?)?.toInt() ?? 0,
      retryDelaySeconds: (json['retry_delay_seconds'] as num?)?.toInt() ?? 10,
      scheduledAt: json['scheduled_at'] != null
          ? DateTime.parse(json['scheduled_at'] as String)
          : null,
      startedAt: json['started_at'] != null
          ? DateTime.parse(json['started_at'] as String)
          : null,
      completedAt: json['completed_at'] != null
          ? DateTime.parse(json['completed_at'] as String)
          : null,
      assignedWorker: json['assigned_worker'] as String?,
      result: json['result'] as Map<String, dynamic>?,
      errorMessage: json['error_message'] as String?,
      createdAt: DateTime.parse(json['created_at'] as String),
      updatedAt: DateTime.parse(json['updated_at'] as String),
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'job_type': jobType,
        'payload': payload,
        'status': status.value,
        'priority': priority.value,
        'max_retries': maxRetries,
        'retry_count': retryCount,
        'retry_delay_seconds': retryDelaySeconds,
        'scheduled_at': scheduledAt?.toIso8601String(),
        'started_at': startedAt?.toIso8601String(),
        'completed_at': completedAt?.toIso8601String(),
        'assigned_worker': assignedWorker,
        'result': result,
        'error_message': errorMessage,
        'created_at': createdAt.toIso8601String(),
        'updated_at': updatedAt.toIso8601String(),
      };

  Job copyWith({
    JobStatus? status,
    int? retryCount,
    Map<String, dynamic>? result,
    String? errorMessage,
    DateTime? updatedAt,
  }) {
    return Job(
      id: id,
      jobType: jobType,
      payload: payload,
      status: status ?? this.status,
      priority: priority,
      maxRetries: maxRetries,
      retryCount: retryCount ?? this.retryCount,
      retryDelaySeconds: retryDelaySeconds,
      scheduledAt: scheduledAt,
      startedAt: startedAt,
      completedAt: completedAt,
      assignedWorker: assignedWorker,
      result: result ?? this.result,
      errorMessage: errorMessage ?? this.errorMessage,
      createdAt: createdAt,
      updatedAt: updatedAt ?? this.updatedAt,
    );
  }
}
