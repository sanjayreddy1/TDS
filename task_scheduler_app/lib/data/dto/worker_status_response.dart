import 'package:task_scheduler_app/domain/models/worker.dart';

class WorkerListResponse {
  final List<Worker> workers;
  final int total;

  WorkerListResponse({required this.workers, required this.total});

  factory WorkerListResponse.fromJson(Map<String, dynamic> json) {
    return WorkerListResponse(
      workers: (json['workers'] as List<dynamic>)
          .map((w) => Worker.fromJson(w as Map<String, dynamic>))
          .toList(),
      total: (json['total'] as num).toInt(),
    );
  }
}

class RegisterWorkerRequest {
  final String name;
  final List<String> tags;

  RegisterWorkerRequest({required this.name, this.tags = const []});

  Map<String, dynamic> toJson() => {'name': name, 'tags': tags};
}
