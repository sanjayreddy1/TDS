import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
import 'package:task_scheduler_app/domain/enums/priority.dart';
import 'package:task_scheduler_app/domain/models/job.dart';
import 'package:task_scheduler_app/presentation/widgets/status_badge.dart';

class JobCard extends StatelessWidget {
  final Job job;
  final VoidCallback? onTap;

  const JobCard({super.key, required this.job, this.onTap});

  @override
  Widget build(BuildContext context) {
    final dateFormat = DateFormat('MMM dd, HH:mm');

    return Card(
      margin: const EdgeInsets.only(bottom: 8),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(8),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Text(
                          job.jobType,
                          style: Theme.of(context).textTheme.bodyLarge?.copyWith(
                                fontWeight: FontWeight.w600,
                              ),
                        ),
                        const SizedBox(width: 8),
                        StatusBadge(status: job.status.value),
                        const SizedBox(width: 8),
                        Text(
                          job.priority.value.toUpperCase(),
                          style: TextStyle(
                            fontSize: 11,
                            color: _priorityColor(job.priority),
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 4),
                    Text(
                      'ID: ${job.id.substring(0, 8)}...',
                      style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                            fontFamily: 'monospace',
                            fontSize: 12,
                          ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      'Created: ${dateFormat.format(job.createdAt)}',
                      style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                            fontSize: 12,
                          ),
                    ),
                    if (job.assignedWorker != null) ...[
                      const SizedBox(height: 2),
                      Text(
                        'Worker: ${job.assignedWorker!.substring(0, 8)}...',
                        style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                              fontSize: 12,
                            ),
                      ),
                    ],
                    if (job.errorMessage != null && job.errorMessage!.isNotEmpty)
                      Padding(
                        padding: const EdgeInsets.only(top: 4),
                        child: Text(
                          job.errorMessage!,
                          style: const TextStyle(
                            fontSize: 12,
                            color: Color(0xFFEF4444),
                          ),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                  ],
                ),
              ),
              if (job.retryCount > 0)
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                  decoration: BoxDecoration(
                    color: const Color(0x33EAB308),
                    borderRadius: BorderRadius.circular(4),
                  ),
                  child: Text(
                    'R${job.retryCount}/${job.maxRetries}',
                    style: const TextStyle(
                      fontSize: 10,
                      color: Color(0xFFEAB308),
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
              const SizedBox(width: 8),
              const Icon(Icons.chevron_right, color: Color(0xFF64748B)),
            ],
          ),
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
}
