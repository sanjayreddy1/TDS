class Heartbeat {
  final String workerId;
  final String workerName;
  final String status;
  final String? currentJob;
  final DateTime timestamp;

  Heartbeat({
    required this.workerId,
    required this.workerName,
    required this.status,
    this.currentJob,
    DateTime? timestamp,
  }) : timestamp = timestamp ?? DateTime.now();

  factory Heartbeat.fromJson(Map<String, dynamic> json) {
    return Heartbeat(
      workerId: json['worker_id'] as String,
      workerName: json['worker_name'] as String,
      status: json['status'] as String,
      currentJob: json['current_job'] as String?,
      timestamp: json['timestamp'] != null
          ? DateTime.parse(json['timestamp'] as String)
          : DateTime.now(),
    );
  }

  Map<String, dynamic> toJson() => {
        'worker_id': workerId,
        'worker_name': workerName,
        'status': status,
        'current_job': currentJob,
        'timestamp': timestamp.toIso8601String(),
      };
}
