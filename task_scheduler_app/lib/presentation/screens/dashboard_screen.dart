import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'package:task_scheduler_app/application/providers/metrics_provider.dart';
import 'package:task_scheduler_app/presentation/widgets/stats_card.dart';
import 'package:task_scheduler_app/presentation/routes/app_router.dart';

class DashboardScreen extends StatefulWidget {
  const DashboardScreen({super.key});

  @override
  State<DashboardScreen> createState() => _DashboardScreenState();
}

class _DashboardScreenState extends State<DashboardScreen> {
  @override
  void initState() {
    super.initState();
    Future.microtask(() {
      context.read<MetricsProvider>().loadMetrics();
      context.read<MetricsProvider>().startAutoRefresh();
    });
  }

  @override
  void dispose() {
    context.read<MetricsProvider>().stopAutoRefresh();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Task Scheduler'),
        actions: [
          IconButton(
            icon: const Icon(Icons.settings),
            onPressed: () => Navigator.pushNamed(context, AppRouter.settings),
          ),
        ],
      ),
      body: Consumer<MetricsProvider>(
        builder: (context, metrics, _) {
          if (metrics.isLoading && metrics.workersTotal == 0) {
            return const Center(child: CircularProgressIndicator());
          }

          return RefreshIndicator(
            onRefresh: metrics.loadMetrics,
            child: ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Row(
                  children: [
                    Expanded(
                      child: StatsCard(
                        title: 'Workers Online',
                        value: '${metrics.workersOnline}',
                        color: const Color(0xFF22C55E),
                        icon: Icons.computer,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: StatsCard(
                        title: 'Total Workers',
                        value: '${metrics.workersTotal}',
                        color: const Color(0xFF38BDF8),
                        icon: Icons.dns,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: StatsCard(
                        title: 'Queue Size',
                        value: '${metrics.queueSize}',
                        color: const Color(0xFFEAB308),
                        icon: Icons.queue,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                Row(
                  children: [
                    Expanded(
                      child: StatsCard(
                        title: 'Running',
                        value: '${metrics.jobsRunning}',
                        color: const Color(0xFF38BDF8),
                        icon: Icons.play_circle,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: StatsCard(
                        title: 'Completed',
                        value: '${metrics.jobsCompleted}',
                        color: const Color(0xFF22C55E),
                        icon: Icons.check_circle,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: StatsCard(
                        title: 'Failed',
                        value: '${metrics.jobsFailed}',
                        color: const Color(0xFFEF4444),
                        icon: Icons.error,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 24),
                _buildQuickActions(context),
                const SizedBox(height: 24),
                if (metrics.error != null)
                  Card(
                    child: Padding(
                      padding: const EdgeInsets.all(16),
                      child: Row(
                        children: [
                          const Icon(Icons.warning, color: Color(0xFFEAB308)),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              'Connection error: ${metrics.error}',
                              style: const TextStyle(color: Color(0xFFEAB308)),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                if (metrics.version.isNotEmpty)
                  Center(
                    child: Text(
                      'v${metrics.version}',
                      style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                            fontSize: 12,
                          ),
                    ),
                  ),
              ],
            ),
          );
        },
      ),
      bottomNavigationBar: _buildNavigation(),
    );
  }

  Widget _buildQuickActions(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          'Quick Actions',
          style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                fontSize: 16,
              ),
        ),
        const SizedBox(height: 12),
        Row(
          children: [
            Expanded(
              child: _ActionButton(
                icon: Icons.add,
                label: 'Create Job',
                color: const Color(0xFF38BDF8),
                onTap: () => Navigator.pushNamed(context, AppRouter.createJob),
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: _ActionButton(
                icon: Icons.list,
                label: 'View Jobs',
                color: const Color(0xFF22C55E),
                onTap: () => Navigator.pushNamed(context, AppRouter.jobs),
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: _ActionButton(
                icon: Icons.computer,
                label: 'Workers',
                color: const Color(0xFFEAB308),
                onTap: () => Navigator.pushNamed(context, AppRouter.workers),
              ),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildNavigation() {
    return Container(
      decoration: const BoxDecoration(
        border: Border(
          top: BorderSide(color: Color(0xFF334155)),
        ),
      ),
      child: BottomNavigationBar(
        backgroundColor: const Color(0xFF1E293B),
        selectedItemColor: const Color(0xFF38BDF8),
        unselectedItemColor: const Color(0xFF64748B),
        currentIndex: 0,
        items: const [
          BottomNavigationBarItem(icon: Icon(Icons.dashboard), label: 'Dashboard'),
          BottomNavigationBarItem(icon: Icon(Icons.list), label: 'Jobs'),
          BottomNavigationBarItem(icon: Icon(Icons.computer), label: 'Workers'),
        ],
        onTap: (index) {
          switch (index) {
            case 0:
              break;
            case 1:
              Navigator.pushNamed(context, AppRouter.jobs);
              break;
            case 2:
              Navigator.pushNamed(context, AppRouter.workers);
              break;
          }
        },
      ),
    );
  }
}

class _ActionButton extends StatelessWidget {
  final IconData icon;
  final String label;
  final Color color;
  final VoidCallback onTap;

  const _ActionButton({
    required this.icon,
    required this.label,
    required this.color,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    return Card(
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(8),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 20),
          child: Column(
            children: [
              Icon(icon, color: color, size: 28),
              const SizedBox(height: 8),
              Text(
                label,
                style: const TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
