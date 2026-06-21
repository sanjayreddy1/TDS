import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'package:task_scheduler_app/application/services/auth_service.dart';
import 'package:task_scheduler_app/application/services/scheduler_service.dart';
import 'package:task_scheduler_app/core/constants.dart';
import 'package:task_scheduler_app/core/theme.dart';

class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  final _urlController = TextEditingController();
  final _authService = AuthService();

  @override
  void initState() {
    super.initState();
    _loadSettings();
  }

  Future<void> _loadSettings() async {
    final url = await _authService.getBaseUrl();
    _urlController.text = url ?? AppConstants.defaultBaseUrl;
  }

  @override
  void dispose() {
    _urlController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Settings')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Server Configuration',
                    style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                          fontSize: 14,
                        ),
                  ),
                  const Divider(color: AppTheme.borderDark),
                  const SizedBox(height: 8),
                  TextFormField(
                    controller: _urlController,
                    decoration: const InputDecoration(
                      labelText: 'Base URL',
                      hintText: 'http://localhost:8080',
                    ),
                  ),
                  const SizedBox(height: 16),
                  ElevatedButton(
                    onPressed: _saveUrl,
                    child: const Text('Save & Test Connection'),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 16),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'About',
                    style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                          fontSize: 14,
                        ),
                  ),
                  const Divider(color: AppTheme.borderDark),
                  const SizedBox(height: 8),
                  _aboutRow('App', AppConstants.appName),
                  _aboutRow('Version', '1.0.0'),
                  _aboutRow('Architecture', 'Domain-Driven Design'),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Future<void> _saveUrl() async {
    final url = _urlController.text.trim();
    if (url.isEmpty) return;

    await _authService.saveBaseUrl(url);
    context.read<SchedulerService>().updateBaseUrl(url);

    if (!mounted) return;

    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(
        content: Text('Server URL updated'),
        backgroundColor: Color(0xFF22C55E),
      ),
    );
  }

  Widget _aboutRow(String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label, style: const TextStyle(color: Color(0xFF94A3B8))),
          Text(value),
        ],
      ),
    );
  }
}
