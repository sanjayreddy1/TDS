import 'dart:convert';
import 'dart:io';
import 'package:http/http.dart' as http;
import 'package:task_scheduler_app/core/exceptions/app_exception.dart';
import 'package:task_scheduler_app/core/constants.dart';

class ApiClient {
  String _baseUrl;
  String? _jwtToken;
  final http.Client _client;

  ApiClient({String? baseUrl, http.Client? client})
      : _baseUrl = baseUrl ?? AppConstants.defaultBaseUrl,
        _client = client ?? http.Client();

  String get baseUrl => _baseUrl;

  void updateBaseUrl(String url) {
    _baseUrl = url;
  }

  void setToken(String? token) {
    _jwtToken = token;
  }

  Map<String, String> get _headers {
    final headers = <String, String>{
      HttpHeaders.contentTypeHeader: 'application/json',
      HttpHeaders.acceptHeader: 'application/json',
    };
    if (_jwtToken != null) {
      headers[HttpHeaders.authorizationHeader] = 'Bearer $_jwtToken';
    }
    return headers;
  }

  Future<Map<String, dynamic>> get(String endpoint,
      {Map<String, String>? queryParams}) async {
    try {
      var uri = Uri.parse('$_baseUrl$endpoint');
      if (queryParams != null && queryParams.isNotEmpty) {
        uri = uri.replace(queryParameters: queryParams);
      }
      final response = await _client.get(uri, headers: _headers);
      return _handleResponse(response);
    } on SocketException {
      throw NetworkException('No internet connection');
    }
  }

  Future<Map<String, dynamic>> post(String endpoint,
      {Map<String, dynamic>? body}) async {
    try {
      final uri = Uri.parse('$_baseUrl$endpoint');
      final response = await _client.post(
        uri,
        headers: _headers,
        body: body != null ? jsonEncode(body) : null,
      );
      return _handleResponse(response);
    } on SocketException {
      throw NetworkException('No internet connection');
    }
  }

  Future<Map<String, dynamic>> put(String endpoint,
      {Map<String, dynamic>? body}) async {
    try {
      final uri = Uri.parse('$_baseUrl$endpoint');
      final response = await _client.put(
        uri,
        headers: _headers,
        body: body != null ? jsonEncode(body) : null,
      );
      return _handleResponse(response);
    } on SocketException {
      throw NetworkException('No internet connection');
    }
  }

  Future<Map<String, dynamic>> delete(String endpoint) async {
    try {
      final uri = Uri.parse('$_baseUrl$endpoint');
      final response = await _client.delete(uri, headers: _headers);
      return _handleResponse(response);
    } on SocketException {
      throw NetworkException('No internet connection');
    }
  }

  Map<String, dynamic> _handleResponse(http.Response response) {
    final body = response.body.isNotEmpty
        ? jsonDecode(response.body) as Map<String, dynamic>
        : <String, dynamic>{};

    if (response.statusCode >= 200 && response.statusCode < 300) {
      return body;
    }

    final message = body['message'] as String? ?? 'Unknown error';
    switch (response.statusCode) {
      case 400:
        throw ServerException(message, statusCode: 400);
      case 401:
        throw ServerException(message, statusCode: 401);
      case 404:
        throw NotFoundException(message);
      case 409:
        throw ServerException(message, statusCode: 409);
      case 500:
        throw ServerException(message, statusCode: 500);
      default:
        throw ServerException(message, statusCode: response.statusCode);
    }
  }

  void dispose() {
    _client.close();
  }
}
