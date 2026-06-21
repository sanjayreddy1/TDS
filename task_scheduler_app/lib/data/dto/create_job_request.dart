class CreateJobRequest {
  final String jobType;
  final Map<String, dynamic> payload;
  final String? priority;
  final DateTime? scheduledAt;
  final int? maxRetries;
  final int? retryDelaySeconds;

  CreateJobRequest({
    required this.jobType,
    required this.payload,
    this.priority,
    this.scheduledAt,
    this.maxRetries,
    this.retryDelaySeconds,
  });

  Map<String, dynamic> toJson() => {
        'job_type': jobType,
        'payload': payload,
        if (priority != null) 'priority': priority,
        if (scheduledAt != null) 'scheduled_at': scheduledAt!.toIso8601String(),
        if (maxRetries != null) 'max_retries': maxRetries,
        if (retryDelaySeconds != null) 'retry_delay_seconds': retryDelaySeconds,
      };
}
