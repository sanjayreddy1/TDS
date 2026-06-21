class Endpoints {
  static const String health = '/api/v1/health';
  static const String ping = '/api/v1/ping';
  static const String metrics = '/api/v1/metrics';
  static const String jobs = '/api/v1/jobs';
  static const String claimJob = '/api/v1/jobs/claim';
  static const String deadLetter = '/api/v1/jobs/dead-letter';
  static const String workers = '/api/v1/workers';
  static const String heartbeat = '/api/v1/heartbeat';

  static String jobDetail(String id) => '/api/v1/jobs/$id';
  static String cancelJob(String id) => '/api/v1/jobs/$id/cancel';
  static String submitResult(String id) => '/api/v1/jobs/$id/result';
  static String replayDeadLetter(String id) =>
      '/api/v1/jobs/dead-letter/$id/replay';
}
