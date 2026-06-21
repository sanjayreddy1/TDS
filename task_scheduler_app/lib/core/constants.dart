class AppConstants {
  static const String appName = 'Task Scheduler';
  static const String apiPrefix = '/api/v1';
  static const int defaultPageSize = 20;

  static const String baseUrlKey = 'base_url';
  static const String defaultBaseUrl = 'http://localhost:8080';
  static const String jwtTokenKey = 'jwt_token';

  static const Duration healthCheckInterval = Duration(seconds: 30);
  static const Duration refreshInterval = Duration(seconds: 5);
}
