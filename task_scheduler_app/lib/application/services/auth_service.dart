import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:task_scheduler_app/core/constants.dart';

class AuthService {
  final FlutterSecureStorage _storage;

  AuthService() : _storage = const FlutterSecureStorage();

  Future<String?> getToken() async {
    return await _storage.read(key: AppConstants.jwtTokenKey);
  }

  Future<void> saveToken(String token) async {
    await _storage.write(key: AppConstants.jwtTokenKey, value: token);
  }

  Future<void> clearToken() async {
    await _storage.delete(key: AppConstants.jwtTokenKey);
  }

  Future<String?> getBaseUrl() async {
    return await _storage.read(key: AppConstants.baseUrlKey);
  }

  Future<void> saveBaseUrl(String url) async {
    await _storage.write(key: AppConstants.baseUrlKey, value: url);
  }

  Future<bool> isAuthenticated() async {
    final token = await getToken();
    return token != null && token.isNotEmpty;
  }
}
