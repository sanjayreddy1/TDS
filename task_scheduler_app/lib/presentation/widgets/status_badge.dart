import 'package:flutter/material.dart';

class StatusBadge extends StatelessWidget {
  final String status;

  const StatusBadge({super.key, required this.status});

  @override
  Widget build(BuildContext context) {
    final (Color bg, Color fg) = _getColors(status);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(4),
      ),
      child: Text(
        status.toUpperCase(),
        style: TextStyle(
          fontSize: 11,
          fontWeight: FontWeight.w600,
          color: fg,
        ),
      ),
    );
  }

  (Color, Color) _getColors(String status) {
    switch (status) {
      case 'completed':
        return (const Color(0x3322C55E), const Color(0xFF22C55E));
      case 'running':
        return (const Color(0x3338BDF8), const Color(0xFF38BDF8));
      case 'failed':
        return (const Color(0x33EF4444), const Color(0xFFEF4444));
      case 'queued':
        return (const Color(0x33EAB308), const Color(0xFFEAB308));
      case 'pending':
        return (const Color(0x3394A3B8), const Color(0xFF94A3B8));
      case 'cancelled':
        return (const Color(0x336B7280), const Color(0xFF6B7280));
      case 'retrying':
        return (const Color(0x33F97316), const Color(0xFFF97316));
      case 'dead_letter':
        return (const Color(0x33DC2626), const Color(0xFFDC2626));
      case 'online':
        return (const Color(0x3322C55E), const Color(0xFF22C55E));
      case 'busy':
        return (const Color(0x33EAB308), const Color(0xFFEAB308));
      case 'offline':
        return (const Color(0x336B7280), const Color(0xFF6B7280));
      default:
        return (const Color(0x3394A3B8), const Color(0xFF94A3B8));
    }
  }
}
