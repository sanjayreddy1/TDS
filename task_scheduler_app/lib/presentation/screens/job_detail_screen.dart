import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
import 'package:provider/provider.dart';
import 'package:task_scheduler_app/application/providers/job_provider.dart';
import 'package:task_scheduler_app/domain/enums/priority.dart';
import 'package:task_scheduler_app/domain/models/job.dart';
import 'package:task_scheduler_app/presentation/widgets/status_badge.dart';

class JobDetailScreen extends StatefulWidget {
  final String jobId;

  const JobDetailScreen({super.key, required this.jobId});

  @override
  State<JobDetailScreen> createState() => _JobDetailScreenState();
}

class _JobDetailScreenState extends State<JobDetailScreen> {
  @override
  void initState() {
    super.initState();
    Future.microtask(
        () => context.read<JobProvider>().loadJobDetail(widget.jobId));
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Job Details'),
      ),
      body: Consumer<JobProvider>(
        builder: (context, provider, _) {
          if (provider.isLoading) {
            return const Center(child: CircularProgressIndicator());
          }

          final job = provider.selectedJob;
          if (job == null) {
            return Center(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  const Icon(Icons.error_outline,
                      size: 48, color: Color(0xFFEF4444)),
                  const SizedBox(height: 16),
                  Text(provider.error ?? 'Job not found'),
                ],
              ),
            );
          }

          return ListView(
            padding: const EdgeInsets.all(16),
            children: [
              _buildHeader(context, job),
              const SizedBox(height: 16),
              _buildInfoSection(context, job),
              const SizedBox(height: 16),
              _buildPayloadSection(context, job),
              if (job.result != null) ...[
                const SizedBox(height: 16),
                _buildResultSection(context, job),
              ],
              if (job.errorMessage != null &&
                  job.errorMessage!.isNotEmpty) ...[
                const SizedBox(height: 16),
                _buildErrorSection(context, job),
              ],
              const SizedBox(height: 24),
              _buildActions(context, job),
            ],
          );
        },
      ),
    );
  }

  Widget _buildHeader(BuildContext context, Job job) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    job.jobType,
                    style: Theme.of(context).textTheme.headlineMedium,
                  ),
                ),
                StatusBadge(status: job.status.value),
              ],
            ),
            const SizedBox(height: 8),
            Row(
              children: [
                _buildInfoChip('Priority', job.priority.value.toUpperCase(),
                    _priorityColor(job.priority)),
                const SizedBox(width: 8),
                if (job.retryCount > 0)
                  _buildInfoChip(
                    'Retries',
                    '${job.retryCount}/${job.maxRetries}',
                    const Color(0xFFEAB308),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildInfoSection(BuildContext context, Job job) {
    final dateFormat = DateFormat('MMM dd, yyyy HH:mm:ss');

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Details',
                style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                      fontSize: 14,
                    )),
            const Divider(color: Color(0xFF334155)),
            _infoRow('Job ID', job.id),
            _infoRow('Created', dateFormat.format(job.createdAt)),
            _infoRow('Updated', dateFormat.format(job.updatedAt)),
            if (job.scheduledAt != null)
              _infoRow('Scheduled', dateFormat.format(job.scheduledAt!)),
            if (job.startedAt != null)
              _infoRow('Started', dateFormat.format(job.startedAt!)),
            if (job.completedAt != null)
              _infoRow('Completed', dateFormat.format(job.completedAt!)),
            if (job.assignedWorker != null)
              _infoRow('Worker', job.assignedWorker!),
          ],
        ),
      ),
    );
  }

  Widget _buildPayloadSection(BuildContext context, Job job) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Payload',
                style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                      fontSize: 14,
                    )),
            const Divider(color: Color(0xFF334155)),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: const Color(0xFF0F172A),
                borderRadius: BorderRadius.circular(8),
              ),
              child: SelectableText(
                _prettyJson(job.payload),
                style: const TextStyle(
                  fontFamily: 'monospace',
                  fontSize: 12,
                  color: Color(0xFFE2E8F0),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildResultSection(BuildContext context, Job job) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Result',
                style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                      fontSize: 14,
                    )),
            const Divider(color: Color(0xFF334155)),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: const Color(0xFF0F172A),
                borderRadius: BorderRadius.circular(8),
              ),
              child: SelectableText(
                _prettyJson(job.result!),
                style: const TextStyle(
                  fontFamily: 'monospace',
                  fontSize: 12,
                  color: Color(0xFF22C55E),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildErrorSection(BuildContext context, Job job) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Error',
                style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                      fontSize: 14,
                      color: Color(0xFFEF4444),
                    )),
            const Divider(color: Color(0xFF334155)),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: const Color(0xFF0F172A),
                borderRadius: BorderRadius.circular(8),
              ),
              child: SelectableText(
                job.errorMessage!,
                style: const TextStyle(
                  fontFamily: 'monospace',
                  fontSize: 12,
                  color: Color(0xFFEF4444),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildActions(BuildContext context, Job job) {
    final canCancel = job.status.value != 'cancelled' &&
        job.status.value != 'completed';
    final canReplay = job.status.value == 'dead_letter';

    if (!canCancel && !canReplay) return const SizedBox.shrink();

    return Row(
      children: [
        if (canCancel)
          Expanded(
            child: OutlinedButton.icon(
              onPressed: () => _cancelJob(context, job.id),
              icon: const Icon(Icons.cancel),
              label: const Text('Cancel Job'),
              style: OutlinedButton.styleFrom(
                foregroundColor: const Color(0xFFEF4444),
                side: const BorderSide(color: Color(0xFFEF4444)),
              ),
            ),
          ),
        if (canReplay) ...[
          if (canCancel) const SizedBox(width: 12),
          Expanded(
            child: ElevatedButton.icon(
              onPressed: () => _replayJob(context, job.id),
              icon: const Icon(Icons.replay),
              label: const Text('Replay'),
            ),
          ),
        ],
      ],
    );
  }

  Future<void> _cancelJob(BuildContext context, String id) async {
    final confirm = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: const Color(0xFF1E293B),
        title: const Text('Cancel Job'),
        content: const Text('Are you sure you want to cancel this job?'),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('No'),
          ),
          ElevatedButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Yes, Cancel'),
          ),
        ],
      ),
    );

    if (confirm == true && mounted) {
      await context.read<JobProvider>().cancelJob(id);
      if (mounted) {
        context.read<JobProvider>().loadJobDetail(widget.jobId);
      }
    }
  }

  Future<void> _replayJob(BuildContext context, String id) async {
    await context.read<JobProvider>().replayDeadLetter(id);
    if (mounted) {
      context.read<JobProvider>().loadJobDetail(widget.jobId);
    }
  }

  Widget _infoRow(String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 100,
            child: Text(
              label,
              style: const TextStyle(
                color: Color(0xFF94A3B8),
                fontSize: 13,
              ),
            ),
          ),
          Expanded(
            child: SelectableText(
              value,
              style: const TextStyle(
                fontSize: 13,
                fontFamily: 'monospace',
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildInfoChip(String label, String value, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: color.withOpacity(0.2),
        borderRadius: BorderRadius.circular(4),
      ),
      child: Text(
        '$label: $value',
        style: TextStyle(
          fontSize: 11,
          fontWeight: FontWeight.w600,
          color: color,
        ),
      ),
    );
  }

  Color _priorityColor(Priority priority) {
    switch (priority) {
      case Priority.critical:
        return const Color(0xFFEF4444);
      case Priority.high:
        return const Color(0xFFF97316);
      case Priority.medium:
        return const Color(0xFFEAB308);
      case Priority.low:
        return const Color(0xFF94A3B8);
    }
  }

  String _prettyJson(Map<String, dynamic> json) {
    try {
      const encoder = JsonEncoder.withIndent('  ');
      return encoder.convert(json);
    } catch (_) {
      return json.toString();
    }
  }
}
