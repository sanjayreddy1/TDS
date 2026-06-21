enum JobStatus {
  pending,
  queued,
  running,
  completed,
  failed,
  cancelled,
  retrying,
  deadLetter;

  String get value {
    switch (this) {
      case JobStatus.deadLetter:
        return 'dead_letter';
      default:
        return name;
    }
  }

  static JobStatus fromString(String s) {
    return JobStatus.values.firstWhere(
      (e) => e.value == s,
      orElse: () => JobStatus.pending,
    );
  }
}
