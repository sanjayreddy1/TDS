enum WorkerStatus {
  online,
  offline,
  busy;

  String get value => name;

  static WorkerStatus fromString(String s) {
    return WorkerStatus.values.firstWhere(
      (e) => e.value == s,
      orElse: () => WorkerStatus.offline,
    );
  }
}
