import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'package:task_scheduler_app/application/providers/worker_provider.dart';
import 'package:task_scheduler_app/presentation/widgets/worker_card.dart';
import 'package:task_scheduler_app/presentation/widgets/stats_card.dart';

class WorkersScreen extends StatefulWidget {
  const WorkersScreen({super.key});

  @override
  State<WorkersScreen> createState() => _WorkersScreenState();
}

class _WorkersScreenState extends State<WorkersScreen> {
  @override
  void initState() {
    super.initState();
    Future.microtask(() => context.read<WorkerProvider>().loadWorkers());
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Workers'),
        actions: [
          IconButton(
            icon: const Icon(Icons.refresh),
            onPressed: () => context.read<WorkerProvider>().loadWorkers(),
          ),
        ],
      ),
      body: Consumer<WorkerProvider>(
        builder: (context, provider, _) {
          if (provider.isLoading && provider.workers.isEmpty) {
            return const Center(child: CircularProgressIndicator());
          }

          return RefreshIndicator(
            onRefresh: provider.loadWorkers,
            child: ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Row(
                  children: [
                    Expanded(
                      child: StatsCard(
                        title: 'Online',
                        value: '${provider.onlineCount}',
                        color: const Color(0xFF22C55E),
                        icon: Icons.check_circle,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: StatsCard(
                        title: 'Busy',
                        value: '${provider.busyCount}',
                        color: const Color(0xFFEAB308),
                        icon: Icons.play_circle,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: StatsCard(
                        title: 'Offline',
                        value: '${provider.offlineCount}',
                        color: const Color(0xFF6B7280),
                        icon: Icons.cancel,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 16),
                if (provider.workers.isEmpty)
                  const Center(
                    child: Padding(
                      padding: EdgeInsets.all(32),
                      child: Text('No registered workers'),
                    ),
                  )
                else
                  ...provider.workers
                      .map((w) => WorkerCard(worker: w))
                      .toList(),
              ],
            ),
          );
        },
      ),
    );
  }
}
