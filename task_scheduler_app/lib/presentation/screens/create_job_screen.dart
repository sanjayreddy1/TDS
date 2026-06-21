import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'package:task_scheduler_app/application/providers/job_provider.dart';
import 'package:task_scheduler_app/data/dto/create_job_request.dart';

class CreateJobScreen extends StatefulWidget {
  const CreateJobScreen({super.key});

  @override
  State<CreateJobScreen> createState() => _CreateJobScreenState();
}

class _CreateJobScreenState extends State<CreateJobScreen> {
  final _formKey = GlobalKey<FormState>();
  final _typeController = TextEditingController();
  final _payloadController = TextEditingController(text: '{}');
  String _selectedPriority = 'medium';
  bool _isScheduled = false;
  DateTime? _scheduledDate;
  TimeOfDay? _scheduledTime;
  bool _isSubmitting = false;

  @override
  void dispose() {
    _typeController.dispose();
    _payloadController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Create Job')),
      body: Form(
        key: _formKey,
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            TextFormField(
              controller: _typeController,
              decoration: const InputDecoration(labelText: 'Job Type'),
              validator: (v) =>
                  v == null || v.isEmpty ? 'Required' : null,
            ),
            const SizedBox(height: 16),
            DropdownButtonFormField<String>(
              value: _selectedPriority,
              decoration: const InputDecoration(labelText: 'Priority'),
              items: ['low', 'medium', 'high', 'critical']
                  .map((p) => DropdownMenuItem(value: p, child: Text(p)))
                  .toList(),
              onChanged: (v) => setState(() => _selectedPriority = v!),
            ),
            const SizedBox(height: 16),
            TextFormField(
              controller: _payloadController,
              decoration: const InputDecoration(labelText: 'Payload (JSON)'),
              maxLines: 8,
              validator: (v) {
                if (v == null || v.isEmpty) return 'Required';
                try {
                  final parsed = jsonDecode(v);
                  if (parsed is! Map) return 'Must be a JSON object';
                  return null;
                } catch (_) {
                  return 'Invalid JSON';
                }
              },
            ),
            const SizedBox(height: 16),
            SwitchListTile(
              title: const Text('Schedule for later'),
              value: _isScheduled,
              onChanged: (v) => setState(() => _isScheduled = v),
            ),
            if (_isScheduled) ...[
              const SizedBox(height: 8),
              ListTile(
                title: Text(
                  _scheduledDate != null && _scheduledTime != null
                      ? '${_scheduledDate!.toIso8601String().substring(0, 10)} ${_scheduledTime!.format(context)}'
                      : 'Select date & time',
                ),
                trailing: const Icon(Icons.calendar_today),
                onTap: _pickDateTime,
              ),
            ],
            const SizedBox(height: 24),
            ElevatedButton(
              onPressed: _isSubmitting ? null : _submitJob,
              child: _isSubmitting
                  ? const SizedBox(
                      width: 20,
                      height: 20,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Text('Create Job'),
            ),
          ],
        ),
      ),
    );
  }

  Future<void> _pickDateTime() async {
    final date = await showDatePicker(
      context: context,
      initialDate: DateTime.now().add(const Duration(hours: 1)),
      firstDate: DateTime.now(),
      lastDate: DateTime.now().add(const Duration(days: 365)),
    );
    if (date == null) return;

    final time = await showTimePicker(
      context: context,
      initialTime: TimeOfDay.fromDateTime(
          DateTime.now().add(const Duration(hours: 1))),
    );
    if (time == null) return;

    setState(() {
      _scheduledDate = date;
      _scheduledTime = time;
    });
  }

  Future<void> _submitJob() async {
    if (!_formKey.currentState!.validate()) return;

    DateTime? scheduledAt;
    if (_isScheduled && _scheduledDate != null && _scheduledTime != null) {
      scheduledAt = DateTime(
        _scheduledDate!.year,
        _scheduledDate!.month,
        _scheduledDate!.day,
        _scheduledTime!.hour,
        _scheduledTime!.minute,
      );
    }

    final payload = Map<String, dynamic>.from(
        jsonDecode(_payloadController.text) as Map);

    setState(() => _isSubmitting = true);

    final success = await context.read<JobProvider>().createJob(
          CreateJobRequest(
            jobType: _typeController.text.trim(),
            payload: payload,
            priority: _selectedPriority,
            scheduledAt: scheduledAt,
          ),
        );

    setState(() => _isSubmitting = false);

    if (success && mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Job created successfully'),
          backgroundColor: Color(0xFF22C55E),
        ),
      );
      Navigator.pop(context);
    } else if (mounted) {
      final error = context.read<JobProvider>().error;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(error ?? 'Failed to create job'),
          backgroundColor: const Color(0xFFEF4444),
        ),
      );
    }
  }
}
