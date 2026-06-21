import 'package:task_scheduler_app/domain/enums/worker_status.dart';

class Worker {
  final String id;
  final String name;
  final WorkerStatus status;
  final String? currentJob;
  final List<String> tags;
  final DateTime lastHeartbeat;
  final DateTime registeredAt;

  Worker({
    required this.id,
    required this.name,
    required this.status,
    this.currentJob,
    this.tags = const [],
    required this.lastHeartbeat,
    required this.registeredAt,
  });

  factory Worker.fromJson(Map<String, dynamic> json) {
    return Worker(
      id: json['id'] as String,
      name: json['name'] as String,
      status: WorkerStatus.fromString(json['status'] as String),
      currentJob: json['current_job'] as String?,
      tags: (json['tags'] as List<dynamic>?)?.cast<String>() ?? [],
      lastHeartbeat: DateTime.parse(json['last_heartbeat'] as String),
      registeredAt: DateTime.parse(json['registered_at'] as String),
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'name': name,
        'status': status.value,
        'current_job': currentJob,
        'tags': tags,
        'last_heartbeat': lastHeartbeat.toIso8601String(),
        'registered_at': registeredAt.toIso8601String(),
      };
}
